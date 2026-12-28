// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! How messages of the bus travel. The bus trusts no path: a transport may
//! lose, repeat, delay or reorder messages, and whoever controls it reads
//! and changes nothing.

use alloc::vec::Vec;
use core::net::SocketAddr;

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
    matches!(
        MessageKind::of_message(message),
        Some(MessageKind::SessionAnnouncement | MessageKind::AnnouncementWithLine)
    )
}

/// Whom a device lets near that is in no group with it: a new device, or the
/// host of a group to join ([`crate::bus::joining`]). No connection of the
/// group is made or taken so.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Door {
    /// Nobody.
    #[default]
    Closed,
    /// Whoever comes.
    Open,
    /// The one at these addresses, which this device goes to, again when the
    /// connection ends.
    To(Vec<SocketAddr>),
    /// The same with addresses that another device of the group named: none of
    /// them leads to this device itself.
    Named(Vec<SocketAddr>),
    /// The new devices that announce themselves on the network. This device
    /// goes to one after another, until the bus names one.
    Search,
}

/// An end at the door whose device the bus did not name yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Guest {
    /// Where its messages come from, and the answers go.
    pub address: Address,
    /// Whether this device went to it.
    pub visited: bool,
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

    /// Whether it is known which way to `device` stays. Until then a message for it
    /// may go over several connections.
    fn is_settled(&self, _device: &DeviceId) -> bool {
        true
    }

    /// The number of the connection that carries what goes to `device`: all of it
    /// comes, in its order, as long as that one is there. None where a message may
    /// get lost.
    fn connection(&self, _device: &DeviceId) -> Option<u64> {
        None
    }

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

    /// Opens the door, or closes it: the guests go then. A connection whose
    /// device the bus named stays, as any other of the group.
    fn door(&mut self, _door: Door) {}

    /// Who is at the door now.
    fn guests(&self) -> Vec<Guest> {
        Vec::new()
    }

    /// Whether there is a new device to go to that did not have its turn yet:
    /// [`Door::Search`].
    fn searches(&self) -> bool {
        false
    }

    /// Ends the connection with a guest, once what was sent to it is there.
    /// This device does not go to the same one again while the door stays as
    /// it is.
    fn dismiss(&mut self, _guest: &Address) {}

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
    use std::collections::{BTreeMap, BTreeSet, VecDeque};
    use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
    use std::vec::Vec;

    use core::net::{Ipv4Addr, SocketAddr};

    use cpb::codec::MessageKind;

    use super::{Address, Door, Guest, Path, SendError, To, Transport, announces};
    use crate::bus::DeviceId;
    use crate::bus::link::MAX_STRANGE_MESSAGES;

    struct Port {
        device: DeviceId,
        up: bool,
        inbox: VecDeque<(Address, Vec<u8>)>,
        waker: Option<Arc<dyn Fn() + Send + Sync>>,
        /// It is in no group: whoever has a path to it met it at a door.
        new: bool,
        door: Door,
        /// What it said last to everybody of its session.
        announced: Vec<u8>,
    }

    impl Port {
        fn new(device: DeviceId, new: bool) -> Port {
            Port {
                device,
                up: true,
                inbox: VecDeque::new(),
                waker: None,
                new,
                door: Door::Closed,
                announced: Vec::new(),
            }
        }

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
        held: Vec<(usize, Address, bool, Vec<u8>)>,
        /// How often a device closed the connection of two of them.
        ended: BTreeMap<(usize, usize), u64>,
        /// Who the second no longer knows since then, and how many messages that one
        /// sent it over the connection there is, but for packets.
        strange: BTreeMap<(usize, usize), usize>,
        /// What each port said to every device since the messages are held
        /// back, also when nobody was there.
        said: BTreeSet<(usize, Vec<u8>)>,
        /// The pairs of ports with no path between them.
        parted: Vec<(usize, usize)>,
        /// Those whose connection one of them closed.
        closed: Vec<(usize, usize)>,
        /// Who, of a new device and another one, knows by the bus who the other
        /// is.
        named: Vec<(usize, usize)>,
        /// Who does not know yet whose the connection of another device of the group is.
        unnamed: Vec<(usize, usize)>,
        /// Who goes to whom no longer: it was the wrong one.
        dismissed: Vec<(usize, usize)>,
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
        /// Whether it is one that its sender says to every device: it went to all
        /// at once, or did before.
        pub all: bool,
        /// The message.
        pub bytes: Vec<u8>,
        /// The connection it goes over, among those of the two: what is on its way is
        /// lost when a device closes it. [`Flying::ANY`] is of none, as when somebody
        /// repeats what they heard.
        pub line: u64,
    }

    impl Flying {
        /// See [`Flying::line`].
        pub const ANY: u64 = u64::MAX;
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

        /// Whether both have the path between them that two devices of one group
        /// have on a network.
        fn meet(&self, a: usize, b: usize) -> bool {
            let up = |p: usize| self.ports.get(p).is_some_and(|p| p.up);
            a != b && up(a) && up(b) && self.joined(a, b)
        }

        /// The connection of two ports, by its number.
        fn line(&self, a: usize, b: usize) -> u64 {
            self.ended.get(&(a.min(b), a.max(b))).copied().unwrap_or_default()
        }

        /// One of the two closed the connection: what was on its way is lost, and what
        /// came of it and nobody took.
        fn end(&mut self, a: usize, b: usize) {
            let pair = (a.min(b), a.max(b));
            self.closed.push(pair);
            let line = self.line(a, b).saturating_add(1);
            self.ended.insert(pair, line);
            self.strange.iter_mut().filter(|((x, y), _)| (*x.min(y), *x.max(y)) == pair).for_each(|(_, n)| *n = 0);
            for (to, from) in [(a, address(b)), (b, address(a))] {
                self.held.retain(|(t, f, ..)| *t != to || Some(*f) != from);
                if let Some(p) = self.ports.get_mut(to) {
                    p.inbox.retain(|(f, _)| Some(*f) != from);
                }
            }
            self.ports.iter().for_each(Port::wake);
        }

        /// Whether `from` sends so much to `to`, which does not know it, that the
        /// connection ends ([`crate::bus::link`]).
        fn is_too_much(&mut self, from: usize, to: usize, message: &[u8]) -> bool {
            let packet = MessageKind::of_message(message) == Some(MessageKind::Packet);
            let Some(sent) = self.strange.get_mut(&(from, to)).filter(|_| !packet) else { return false };
            *sent = sent.saturating_add(1);
            *sent > MAX_STRANGE_MESSAGES
        }

        fn is_new(&self, a: usize, b: usize) -> bool {
            [a, b].iter().any(|p| self.ports.get(*p).is_some_and(|p| p.new))
        }

        /// Whether `a` has a path to the device at `b`, and knows that it is
        /// that one.
        fn knows(&self, a: usize, b: usize) -> bool {
            self.meet(a, b) && (!self.is_new(a, b) || self.named.contains(&(a, b)))
        }

        /// Whom `a` goes to because of its door.
        fn visits(&self, a: usize) -> Option<usize> {
            let door = &self.ports.get(a)?.door;
            let open = |b: &usize| {
                let there = self.ports.get(*b).is_some_and(|p| p.door == Door::Open);
                there && self.meet(a, *b) && !self.dismissed.contains(&(a, *b))
            };
            match door {
                Door::Closed | Door::Open => None,
                Door::To(addrs) | Door::Named(addrs) => addrs.iter().map(|a| usize::from(a.port())).find(open),
                Door::Search => {
                    let new = (0..self.ports.len()).filter(|b| self.ports.get(*b).is_some_and(|p| p.new));
                    let mut new = new.filter(open);
                    let known = new.clone().find(|b| self.named.contains(&(a, *b)));
                    known.or_else(|| new.next())
                }
            }
        }

        /// Whether a connection of the door is between the two.
        fn at_door(&self, a: usize, b: usize) -> bool {
            self.visits(a) == Some(b) || self.visits(b) == Some(a)
        }

        /// Whether `b` is a guest of `a`. It stays one until `a` knows whose the
        /// connection is, also when `b` knows it already and let nobody else in
        /// from then on: what it said before may be on its way still.
        fn is_guest(&self, a: usize, b: usize) -> bool {
            let waits = self.ports.get(a).is_some_and(|p| p.door != Door::Closed);
            let stays = waits && self.meet(a, b) && self.named.contains(&(b, a));
            (self.at_door(a, b) || stays) && !self.named.contains(&(a, b))
        }

        /// The path between a new device and another one is gone, so they have
        /// to meet again.
        fn forget(&mut self, port: usize, other: Option<usize>) {
            let of = |a: usize, b: usize| a == port && other.is_none_or(|o| o == b);
            self.named.retain(|(a, b)| !of(*a, *b) && !of(*b, *a));
        }

        fn put(&mut self, to: usize, from: Address, all: bool, message: &[u8]) {
            self.sent = self.sent.saturating_add(1);
            if self.lose > 0 {
                self.lose = self.lose.saturating_sub(1);
                return;
            }
            let sender = from.as_bytes().first().map(|p| usize::from(*p));
            if sender.is_some_and(|s| !self.joined(s, to)) {
                return;
            }
            if let Some(s) = sender.filter(|s| self.is_too_much(*s, to, message)) {
                return self.end(s, to);
            }
            if self.hold {
                self.held.push((to, from, all, message.to_vec()));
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
                None => s.ports.push(Port::new(device, false)),
            }
            Endpoint { net: self.clone(), port }
        }

        /// The place of a device that is in no group. The others learn from the
        /// bus who it is, and have a path to it only through a door until
        /// [`Network::admitted`].
        pub fn join_new(&self) -> Endpoint {
            let mut s = self.state();
            let port = s.ports.len();
            let mut nobody = [0xee; 32];
            if let Some(last) = nobody.last_mut() {
                *last = u8::try_from(port).unwrap_or(u8::MAX);
            }
            s.ports.push(Port::new(DeviceId(nobody), true));
            Endpoint { net: self.clone(), port }
        }

        /// The new device `device` has what the devices of the group recognize
        /// each other by.
        pub fn admitted(&self, device: DeviceId) {
            let mut s = self.state();
            if let Some(port) = s.port(device) {
                s.strange.retain(|(from, to), _| *from != port && *to != port);
            }
            let ports = &mut s.ports;
            if let Some(p) = ports.iter_mut().find(|p| p.device == device) {
                p.new = false;
            }
            ports.iter().for_each(Port::wake);
        }

        /// The path to and from `device` is there, or gone with what was on
        /// its way.
        pub fn set(&self, device: DeviceId, up: bool) {
            let mut s = self.state();
            if !up && let Some(port) = s.port(device) {
                s.forget(port, None);
            }
            let ports = &mut s.ports;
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

        /// Whom the device lets in now.
        pub fn door(&self, device: DeviceId) -> Option<Door> {
            let s = self.state();
            s.ports.iter().find(|p| p.device == device).map(|p| p.door.clone())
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
            for (to, from, _, m) in held {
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
            let flying = held.into_iter().filter_map(|(to, from, all, bytes)| {
                let from = from.as_bytes().first().map(|p| usize::from(*p))?;
                let line = s.line(from, to);
                Some(Flying { from: port(from)?, to: port(to)?, all, bytes, line })
            });
            flying.collect()
        }

        /// A message arrives, if there is still a path for it.
        pub fn deliver(&self, m: &Flying) {
            let mut s = self.state();
            let (Some(from), Some(to)) = (s.port(m.from), s.port(m.to)) else { return };
            let there = s.joined(from, to) && m.line >= s.line(from, to);
            let Some(p) = s.ports.get_mut(to).filter(|p| p.up && there) else { return };
            if let Some(from) = address(from) {
                p.take(from, m.bytes.clone());
            }
        }

        /// The connection of two devices breaks off, with all that is on its way. They
        /// connect again as after one of them closed it.
        pub fn breaks(&self, a: DeviceId, b: DeviceId) {
            let mut s = self.state();
            if let (Some(a), Some(b)) = (s.port(a), s.port(b))
                && s.joined(a, b)
            {
                s.end(a, b);
            }
        }

        /// `device` says to `to` who it is, as it does first on each connection
        /// ([`crate::bus::link`]). A device of the group that `to` has not named yet has
        /// no other way to it: nobody there says anything to such a one.
        pub fn greets(&self, device: DeviceId, to: DeviceId) {
            let mut s = self.state();
            let (Some(from), Some(to)) = (s.port(device), s.port(to)) else { return };
            let Some(said) = s.ports.get(from).map(|p| p.announced.clone()).filter(|m| !m.is_empty()) else { return };
            if let Some(a) = address(from).filter(|_| s.meet(from, to) && !s.is_new(from, to)) {
                s.put(to, a, false, &said);
            }
        }

        /// `device` has a connection with `other` and does not know whose it is until the
        /// bus names it, as a real one does with each ([`crate::bus::link`]).
        pub fn unnamed(&self, device: DeviceId, other: DeviceId) {
            let mut s = self.state();
            if let (Some(at), Some(from)) = (s.port(device), s.port(other)) {
                s.unnamed.push((at, from));
            }
        }

        /// Whether `device` knows whose every connection is.
        pub fn all_named(&self, device: DeviceId) -> bool {
            let s = self.state();
            s.port(device).is_some_and(|at| s.unnamed.iter().all(|(a, _)| *a != at))
        }

        /// The path between two devices is gone, or there again.
        pub fn part(&self, a: DeviceId, b: DeviceId, parted: bool) {
            let mut s = self.state();
            let (Some(a), Some(b)) = (s.port(a), s.port(b)) else { return };
            let pair = (a.min(b), a.max(b));
            s.parted.retain(|p| *p != pair);
            if parted {
                s.parted.push(pair);
                s.forget(a, Some(b));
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

    impl Endpoint {
        /// Where the others find it, for a code.
        pub fn addrs(&self) -> Vec<SocketAddr> {
            let port = u16::try_from(self.port).unwrap_or(u16::MAX);
            [SocketAddr::new(Ipv4Addr::LOCALHOST.into(), port)].into()
        }
    }

    fn place(address: &Address) -> Option<usize> {
        address.as_bytes().first().map(|p| usize::from(*p))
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
                    To::All => !s.is_new(self.port, *p) || s.knows(self.port, *p),
                    To::Device(d, _) => {
                        let is = s.ports.get(*p).is_some_and(|port| port.device == d);
                        is && (!s.is_new(self.port, *p) || s.knows(self.port, *p))
                    }
                    To::Reply(a) => {
                        let there = !s.is_new(self.port, *p) || s.knows(self.port, *p) || s.at_door(self.port, *p);
                        address(*p) == Some(a) && there
                    }
                })
                .collect();
            let said = (self.port, message.to_vec());
            let all = to == To::All || s.said.contains(&said);
            if to == To::All
                && announces(message)
                && let Some(p) = s.ports.get_mut(self.port)
            {
                p.announced = message.to_vec();
            }
            if all && s.hold {
                s.said.insert(said);
            }
            for p in ports {
                s.put(p, from, all, message);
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
            let others = s.ports.iter().enumerate().filter(|(at, _)| s.knows(self.port, *at));
            others.map(|(_, p)| Path { device: p.device, proven: true }).collect()
        }

        fn asks(&self, from: &Address) -> bool {
            let s = self.net.state();
            let new = |p: usize| s.is_new(self.port, p) && !s.named.contains(&(self.port, p));
            place(from).is_some_and(|p| new(p) || s.unnamed.contains(&(self.port, p)))
        }

        fn whose(&mut self, from: &Address, device: DeviceId, _: bool) -> bool {
            let mut s = self.net.state();
            if let Some(p) = place(from).filter(|p| s.unnamed.contains(&(self.port, *p))) {
                s.unnamed.retain(|u| *u != (self.port, p));
                return true;
            }
            let Some(p) = place(from).filter(|p| s.is_new(self.port, *p)) else { return false };
            if let Some(port) = s.ports.get_mut(p).filter(|p| p.new) {
                port.device = device;
            }
            if s.named.contains(&(self.port, p)) {
                return false;
            }
            s.named.push((self.port, p));
            true
        }

        fn door(&mut self, door: Door) {
            let mut s = self.net.state();
            s.dismissed.retain(|(a, _)| *a != self.port);
            if let Some(p) = s.ports.get_mut(self.port) {
                p.door = door;
            }
            s.ports.iter().for_each(Port::wake);
        }

        fn guests(&self) -> Vec<Guest> {
            let s = self.net.state();
            let guests = (0..s.ports.len()).filter(|p| s.is_guest(self.port, *p));
            let visited = s.visits(self.port);
            guests.filter_map(|p| Some(Guest { address: address(p)?, visited: visited == Some(p) })).collect()
        }

        fn searches(&self) -> bool {
            let s = self.net.state();
            s.ports.get(self.port).is_some_and(|p| p.door == Door::Search) && s.visits(self.port).is_some()
        }

        fn dismiss(&mut self, guest: &Address) {
            let mut s = self.net.state();
            let Some(p) = place(guest) else { return };
            let pair = if s.visits(self.port) == Some(p) { (self.port, p) } else { (p, self.port) };
            s.dismissed.push(pair);
            s.ports.iter().for_each(Port::wake);
        }

        fn end(&mut self, device: DeviceId) {
            let mut s = self.net.state();
            let Some(other) = s.port(device) else { return };
            s.forget(self.port, Some(other));
            let pair = (other.min(self.port), other.max(self.port));
            // A guest at the door has another connection, which only `dismiss` ends.
            if s.joined(pair.0, pair.1) && !s.is_new(other, self.port) {
                s.strange.insert((other, self.port), 0);
                s.end(other, self.port);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As on a real network ([`crate::bus::link::Links::guests`]): a device
    /// that knows whose door it is at lets nobody else in, and is a guest there
    /// until the other end knows it too.
    #[test]
    fn a_guest_stays_until_both_know_each_other() {
        let net = Network::default();
        let (host_id, new_id) = (DeviceId([1; 32]), DeviceId([2; 32]));
        let (mut host, mut new) = (net.join(host_id), net.join_new());
        new.door(Door::Open);
        host.door(Door::To(vec![([127, 0, 0, 1], 1).into()]));
        let guest = host.guests()[0].address;
        let there = new.guests()[0].address;
        assert!(new.whose(&there, host_id, true));
        new.door(Door::Closed);
        assert_eq!(new.guests(), []);
        assert_eq!(host.guests().iter().map(|g| g.address).collect::<Vec<_>>(), [guest]);
        assert!(host.whose(&guest, new_id, true));
        assert_eq!(host.guests(), []);
    }

    /// The door of the host closes on a guest that knows it already.
    #[test]
    fn nobody_is_a_guest_at_a_closed_door() {
        let net = Network::default();
        let host_id = DeviceId([1; 32]);
        let (mut host, mut new) = (net.join(host_id), net.join_new());
        new.door(Door::Open);
        host.door(Door::To(vec![([127, 0, 0, 1], 1).into()]));
        let there = new.guests()[0].address;
        assert!(new.whose(&there, host_id, true));
        host.door(Door::Closed);
        assert_eq!(host.guests(), []);
    }
}
