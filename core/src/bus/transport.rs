// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! How messages of the bus travel. The bus trusts no path: a transport may
//! lose, repeat, delay or reorder messages, and whoever controls it reads
//! and changes nothing.

use alloc::vec::Vec;

use cpb::codec::MessageKind;
pub use cpb::device::transmit::TransportAddress as Address;

use crate::bus::DeviceId;
use crate::bus::recognition::Shared;

/// Where a message goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum To {
    /// Every device the transport can reach for the group.
    All,
    /// One device, with the address its last message came from.
    Device(DeviceId, Option<Address>),
    /// The address of the message this one answers.
    Reply(Address),
}

/// Why a message did not go: the code of the system.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SendError {
    /// The system's code; 0 when there is none.
    pub code: i32,
}

/// A device a transport has a way to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Path {
    /// The device.
    pub device: DeviceId,
    /// Whether the device itself is at the other end; else somebody showed
    /// its announcement there, most likely the device, and nothing but its
    /// answer tells.
    pub proven: bool,
}

/// Whether a message to everybody begins a session of this device.
pub fn announces(message: &[u8]) -> bool {
    let kinds = [MessageKind::SessionAnnouncement, MessageKind::AnnouncementWithLine];
    message.get(2).is_some_and(|k| kinds.iter().any(|a| a.value() == *k))
}

/// Carries messages between the devices of a group.
pub trait Transport: Send {
    /// Sends a message, or loses it: the bus and the messages above it
    /// repeat what has to arrive.
    fn send(&mut self, to: To, message: &[u8]) -> Result<(), SendError>;

    /// The next message that came, and where from.
    fn receive(&mut self) -> Option<(Address, Vec<u8>)>;

    /// The other devices there is a path to now. The bus does not know: a
    /// session of a device outlives its connection.
    fn reached(&self) -> Vec<Path>;

    /// Whether the transport wants to know whose the messages from `from`
    /// are ([`Transport::whose`]).
    fn asks(&self, _from: &Address) -> bool {
        false
    }

    /// The bus took a message of `device` that came from `from`. `proven`
    /// says that nobody but the device can have sent it now; an announcement
    /// anybody can send again who heard it. True when `from` was nobody's
    /// before.
    fn whose(&mut self, _from: &Address, _device: DeviceId, _proven: bool) -> bool {
        false
    }

    /// What this device recognizes the devices of its group by, before the
    /// bus says who they are; called again after each change of it.
    fn recognizes(&mut self, _by: &Shared) {}

    /// `device` is no longer in the group: the connections to it end, and
    /// what came over them and was not received is gone. It may come again,
    /// and hears then that it was removed.
    fn end(&mut self, _device: DeviceId) {}

    /// The device takes no further step in its group: no way is open any
    /// longer.
    fn turn_off(&mut self) {}
}

/// The way of a device whose every way is off: what it sends is lost.
#[derive(Clone, Copy, Debug)]
pub struct Nowhere;

impl Transport for Nowhere {
    fn send(&mut self, _: To, _: &[u8]) -> Result<(), SendError> {
        Ok(())
    }

    fn receive(&mut self) -> Option<(Address, Vec<u8>)> {
        None
    }

    fn reached(&self) -> Vec<Path> {
        Vec::new()
    }
}

#[cfg(feature = "std")]
pub use in_memory::{Endpoint, Flying, Network};

#[cfg(feature = "std")]
mod in_memory {
    use std::collections::VecDeque;
    use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
    use std::vec::Vec;

    use super::{Address, Path, SendError, To, Transport};
    use crate::bus::DeviceId;

    struct Port {
        device: DeviceId,
        up: bool,
        inbox: VecDeque<(Address, Vec<u8>)>,
        waker: Option<Arc<dyn Fn() + Send + Sync>>,
    }

    impl Port {
        fn take(&mut self, from: Address, message: Vec<u8>) {
            self.inbox.push_back((from, message));
            self.wake();
        }

        fn wake(&self) {
            if let Some(w) = &self.waker {
                w();
            }
        }
    }

    #[derive(Default)]
    struct State {
        ports: Vec<Port>,
        /// Messages to lose, counted down.
        lose: usize,
        /// Whether messages are held back, and those that are.
        hold: bool,
        held: Vec<(usize, Address, Vec<u8>)>,
        /// The pairs of ports with no path between them.
        parted: Vec<(usize, usize)>,
        /// Those whose connection one of them closed.
        closed: Vec<(usize, usize)>,
        sent: usize,
    }

    /// A message on its way, taken from the network to be delivered later,
    /// changed, twice or never.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Flying {
        /// Who sent it.
        pub from: DeviceId,
        /// Who gets it.
        pub to: DeviceId,
        /// The message.
        pub bytes: Vec<u8>,
    }

    impl State {
        fn port(&self, device: DeviceId) -> Option<usize> {
            self.ports.iter().position(|p| p.device == device)
        }

        /// Whether nothing parts two ports.
        fn joined(&self, a: usize, b: usize) -> bool {
            let pair = (a.min(b), a.max(b));
            !self.parted.contains(&pair) && !self.closed.contains(&pair)
        }

        fn put(&mut self, to: usize, from: Address, message: &[u8]) {
            self.sent = self.sent.saturating_add(1);
            if self.lose > 0 {
                self.lose = self.lose.saturating_sub(1);
                return;
            }
            let sender = from.as_bytes().first().map(|p| usize::from(*p));
            if sender.is_some_and(|s| !self.joined(s, to)) {
                return;
            }
            if self.hold {
                self.held.push((to, from, message.to_vec()));
            } else if let Some(p) = self.ports.get_mut(to).filter(|p| p.up) {
                p.take(from, message.to_vec());
            }
        }
    }

    /// A network in memory, for tests: devices come and go, messages are
    /// lost, held back and let go in any order.
    #[derive(Clone, Default)]
    pub struct Network(Arc<Mutex<State>>);

    /// One byte names a port: a network has 256 at most.
    fn address(port: usize) -> Option<Address> {
        u8::try_from(port).ok().and_then(|p| Address::new(&[p]))
    }

    impl Network {
        fn state(&self) -> MutexGuard<'_, State> {
            self.0.lock().unwrap_or_else(PoisonError::into_inner)
        }

        /// The place of `device` on the network: a new one, or the one it
        /// had, emptied.
        pub fn join(&self, device: DeviceId) -> Endpoint {
            let mut s = self.state();
            let port = s.ports.iter().position(|p| p.device == device).unwrap_or(s.ports.len());
            match s.ports.get_mut(port) {
                Some(p) => p.inbox.clear(),
                None => s.ports.push(Port { device, up: true, inbox: VecDeque::new(), waker: None }),
            }
            Endpoint { net: self.clone(), port }
        }

        /// The path to and from `device` is there, or gone with what was on
        /// its way.
        pub fn set(&self, device: DeviceId, up: bool) {
            let ports = &mut self.state().ports;
            if let Some(p) = ports.iter_mut().find(|p| p.device == device) {
                p.up = up;
                if !up {
                    p.inbox.clear();
                }
            }
            ports.iter().for_each(Port::wake);
        }

        /// Calls `waker` whenever a message or a path comes or goes for
        /// `device`. It must not call the network. False when `device` has
        /// not joined the network: nothing would wake it.
        #[must_use]
        pub fn wakes(&self, device: DeviceId, waker: Arc<dyn Fn() + Send + Sync>) -> bool {
            let mut s = self.state();
            let port = s.ports.iter_mut().find(|p| p.device == device);
            port.map(|p| p.waker = Some(waker)).is_some()
        }

        /// Loses the next `n` messages.
        pub fn lose(&self, n: usize) {
            self.state().lose = n;
        }

        /// Holds messages back from now on.
        pub fn hold(&self) {
            self.state().hold = true;
        }

        /// Loses the last `n` messages held back.
        pub fn drop_held(&self, n: usize) {
            let held = &mut self.state().held;
            held.truncate(held.len().saturating_sub(n));
        }

        /// Lets the held messages go, the last sent first when `reversed`,
        /// and holds no more.
        pub fn release(&self, reversed: bool) {
            let mut s = self.state();
            s.hold = false;
            let mut held = std::mem::take(&mut s.held);
            if reversed {
                held.reverse();
            }
            for (to, from, m) in held {
                if let Some(p) = s.ports.get_mut(to).filter(|p| p.up) {
                    p.take(from, m);
                }
            }
        }

        /// Takes the messages held back so far, which are on their way now.
        pub fn take_held(&self) -> Vec<Flying> {
            let mut s = self.state();
            let held = std::mem::take(&mut s.held);
            let port = |p: usize| s.ports.get(p).map(|p| p.device);
            let flying = held.into_iter().filter_map(|(to, from, bytes)| {
                let from = from.as_bytes().first().map(|p| usize::from(*p))?;
                Some(Flying { from: port(from)?, to: port(to)?, bytes })
            });
            flying.collect()
        }

        /// A message arrives, if there is still a path for it.
        pub fn deliver(&self, m: &Flying) {
            let mut s = self.state();
            let (Some(from), Some(to)) = (s.port(m.from), s.port(m.to)) else { return };
            let there = s.joined(from, to);
            let Some(p) = s.ports.get_mut(to).filter(|p| p.up && there) else { return };
            if let Some(from) = address(from) {
                p.take(from, m.bytes.clone());
            }
        }

        /// The path between two devices is gone, or there again.
        pub fn part(&self, a: DeviceId, b: DeviceId, parted: bool) {
            let mut s = self.state();
            let (Some(a), Some(b)) = (s.port(a), s.port(b)) else { return };
            let pair = (a.min(b), a.max(b));
            s.parted.retain(|p| *p != pair);
            if parted {
                s.parted.push(pair);
            }
            s.ports.iter().for_each(Port::wake);
        }

        /// Whether a device closed a connection that is not there again yet.
        pub fn closed(&self) -> bool {
            !self.state().closed.is_empty()
        }

        /// The devices whose connection was closed connect again. False when
        /// there are none.
        pub fn connect_again(&self) -> bool {
            let mut s = self.state();
            let any = !std::mem::take(&mut s.closed).is_empty();
            if any {
                s.ports.iter().for_each(Port::wake);
            }
            any
        }

        /// The messages sent so far.
        pub fn sent(&self) -> usize {
            self.state().sent
        }
    }

    /// The place of one device on a [`Network`].
    pub struct Endpoint {
        net: Network,
        port: usize,
    }

    impl Transport for Endpoint {
        fn send(&mut self, to: To, message: &[u8]) -> Result<(), SendError> {
            let mut s = self.net.state();
            if !s.ports.get(self.port).is_some_and(|p| p.up) {
                return Err(SendError { code: 0 });
            }
            let from = address(self.port).ok_or(SendError { code: 0 })?;
            let ports: Vec<usize> = (0..s.ports.len())
                .filter(|p| *p != self.port)
                .filter(|p| match to {
                    To::All => true,
                    To::Device(d, _) => s.ports.get(*p).is_some_and(|port| port.device == d),
                    To::Reply(a) => address(*p) == Some(a),
                })
                .collect();
            for p in ports {
                s.put(p, from, message);
            }
            Ok(())
        }

        fn receive(&mut self) -> Option<(Address, Vec<u8>)> {
            self.net.state().ports.get_mut(self.port)?.inbox.pop_front()
        }

        fn reached(&self) -> Vec<Path> {
            let s = self.net.state();
            if !s.ports.get(self.port).is_some_and(|p| p.up) {
                return Vec::new();
            }
            let others = s.ports.iter().enumerate();
            let others = others.filter(|(at, p)| *at != self.port && p.up && s.joined(*at, self.port));
            others.map(|(_, p)| Path { device: p.device, proven: true }).collect()
        }

        fn end(&mut self, device: DeviceId) {
            let mut s = self.net.state();
            let Some(other) = s.port(device) else { return };
            let pair = (other.min(self.port), other.max(self.port));
            if s.joined(pair.0, pair.1) {
                s.closed.push(pair);
                let from = address(other);
                if let Some(p) = s.ports.get_mut(self.port) {
                    p.inbox.retain(|(a, _)| Some(*a) != from);
                }
                s.ports.iter().for_each(Port::wake);
            }
        }
    }
}
