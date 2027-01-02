// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The address by which the others wake this phone (docs/bus-exchange.md, "Waking a
//! device"). The app says by which token its system wakes it; the push service makes an
//! address of that (docs/wake.md), and the card of this phone carries it to the group.
//! Another one is asked for when the token or the group changed, or it got old.

use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};

use cbb_api::v1::{self as api, host_push::Token as Told};
use cbb_core::bus::limits::{ADDRESS_AGAIN_MS, ADDRESS_MOST_MS};
use cbb_core::bus::member::Member;
use cbb_core::bus::waking::{Reached, Renew};
use cbb_core::mailbox::answer::Failure;
use cbb_core::wake::{MAX_TOKEN, Platform, Register, huawei, unified_push};
use zeroize::Zeroizing;

use super::show::wall_ms;
use super::{Inner, args, bus_error, lock};
use crate::mailbox::api_error;

/// What a system gives an app, and the service needs to wake it.
type Token = (Platform, Zeroizing<Vec<u8>>);

type Waits = Sender<Result<(), api::Error>>;

#[derive(Default)]
pub(super) struct Reach(Mutex<Asking>);

#[derive(Default)]
struct Asking {
    /// What the app said last; None before that, and when nothing wakes this phone.
    token: Option<Token>,
    /// Whether a request is on its way. One of a group that ended is cut with its
    /// connection, and its answer comes to nobody.
    on_way: bool,
    /// The app, when it waits for how that ends.
    waits: Vec<Waits>,
    /// How many failed one after the other, and the time before which none goes.
    failed: u32,
    not_before: u64,
}

impl Asking {
    /// The next request goes at once.
    fn anew(&mut self) {
        (self.failed, self.not_before) = (0, 0);
    }

    /// There is none: the service is asked again after the time it named in seconds, or
    /// after longer and longer ones.
    fn fails(&mut self, now: u64, named: Option<u32>) {
        let named = named.map_or(0, |s| u64::from(s) * 1_000);
        let own = ADDRESS_AGAIN_MS.checked_shl(self.failed).unwrap_or(ADDRESS_MOST_MS).min(ADDRESS_MOST_MS);
        self.failed = (self.failed + 1).min(16);
        self.not_before = now.saturating_add(own.max(named));
    }
}

impl Reach {
    /// The network is another one: what failed may work now.
    pub fn moved(&self) {
        lock(&self.0).anew();
    }

    /// The group does not run any more. What still comes for it counts no more, and whoever
    /// waits goes on.
    pub fn ends(&self) {
        let mut a = lock(&self.0);
        a.on_way = false;
        a.waits.clear();
        a.anew();
    }
}

/// The token as the service takes it.
fn token(p: api::HostPush) -> Result<Option<Token>, api::Error> {
    let (platform, token) = match p.token {
        None => return Ok(None),
        Some(Told::Apple(t)) => (Platform::Apple, t),
        Some(Told::AppleSandbox(t)) => (Platform::AppleSandbox, t),
        Some(Told::Google(t)) => (Platform::Google, t.into_bytes()),
        Some(Told::Unifiedpush(u)) => {
            let bad = |_| args("These are no keys of UnifiedPush.");
            let key = u.p256dh.as_slice().try_into().map_err(bad)?;
            let secret = u.auth.as_slice().try_into().map_err(bad)?;
            (Platform::UnifiedPush, unified_push(&u.url, key, secret))
        }
        Some(Told::Huawei(h)) if h.token.is_empty() || h.language.is_empty() => {
            return Err(args("This is no token of Push Kit with its language."));
        }
        Some(Told::Huawei(h)) => (Platform::Huawei, huawei(&h.token, &h.language)),
    };
    if !(1..=MAX_TOKEN).contains(&token.len()) {
        return Err(args("This is no token of a push service."));
    }
    Ok(Some((platform, Zeroizing::new(token))))
}

impl Inner {
    /// The app says by which token its system wakes it. In a group that uses the internet
    /// the answer comes with the address, or with why there is none.
    pub(super) fn reached_by(self: &Arc<Self>, p: api::HostPush) -> Result<(), api::Error> {
        let none = {
            let token = token(p)?;
            let mut a = lock(&self.reach.0);
            a.token = token;
            a.anew();
            a.token.is_none()
        };
        // The group that it comes into asks for the address.
        let Ok(group) = self.group() else { return Ok(()) };
        let (tell, told) = channel();
        let me = self.clone();
        group.does(move |m, now| {
            if none {
                return drop(tell.send(me.sets_reached(m, now, None)));
            }
            // The thread looks at it next.
            lock(&me.reach.0).waits.push(tell);
        });
        // One whose group ended asks no more.
        told.recv().unwrap_or_else(|_| self.open())
    }

    fn sets_reached(&self, m: &mut Member<'_>, now: u64, to: Option<Reached>) -> Result<(), api::Error> {
        if to.is_none() && m.away().push().is_none() {
            return Ok(());
        }
        m.set_push(now, to).map_err(|e| bus_error(&e))
    }

    /// Asks for another address, if this phone needs one. It runs on the group's thread,
    /// and gives when it wants to run again at the latest.
    pub(super) fn looks_reached(self: &Arc<Self>, m: &Member<'_>, now: u64) -> Option<u64> {
        let mut a = lock(&self.reach.0);
        if a.on_way {
            return None;
        }
        // Without the internet nobody could use it. A device that only joins is in no
        // group yet.
        let wanted = a.token.as_ref().filter(|_| m.away().on() && self.in_group());
        let wall = wall_ms();
        let needs = wanted.and_then(|(platform, token)| {
            let of = m.push_for(token);
            let renew = Reached::renew(m.away().push(), wall, &of);
            let asks = Register { platform: *platform, token: token.to_vec(), voids: renew == Renew::Voids };
            (renew != Renew::No).then_some((of, asks))
        });
        let Some((of, asks)) = needs else {
            a.waits.drain(..).for_each(|w| drop(w.send(Ok(()))));
            return None;
        };
        if now < a.not_before {
            return Some(a.not_before);
        }
        a.on_way = true;
        drop(a);
        let me = Arc::downgrade(self);
        self.mail.client(&self.place.push_service()).registers(asks.write(), move |r| {
            let Some(Ok(group)) = me.upgrade().map(|me| me.group()) else { return };
            group.does(move |m, now| {
                let Some(me) = me.upgrade() else { return };
                let r = r.map(|address| Reached { address: Zeroizing::new(address), made_ms: wall, of });
                me.came_reached(m, now, r);
            });
        });
        None
    }

    /// How that request ended. The thread looks next whether the token or the group is
    /// another one meanwhile.
    fn came_reached(&self, m: &mut Member<'_>, now: u64, r: Result<Reached, Failure>) {
        let none = {
            let mut a = lock(&self.reach.0);
            a.on_way = false;
            // The app took the token back.
            a.token.is_none()
        };
        let named = r.as_ref().err().and_then(|f| f.wait);
        let end = r.map_err(|f| api_error(&f)).and_then(|to| self.sets_reached(m, now, (!none).then_some(to)));
        let mut a = lock(&self.reach.0);
        let Err(e) = end else { return a.anew() };
        a.fails(now, named);
        a.waits.drain(..).for_each(|w| drop(w.send(Err(e.clone()))));
        let line = cbb_core::said!("the others cannot wake this phone: {}: {} ({})", e.code, e.message, e.details);
        (self.setup.log)(&line);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each time is twice the one before, up to an hour; the service may name a longer one.
    #[test]
    fn the_waits_grow_up_to_an_hour() {
        let mut a = Asking::default();
        let mut waits = |named| {
            a.fails(0, named);
            a.not_before / ADDRESS_AGAIN_MS
        };
        assert_eq!([(); 8].map(|()| waits(None)), [1, 2, 4, 8, 16, 32, 60, 60]);
        assert_eq!([waits(Some(30)), waits(Some(7_200))], [60, 120]);
        a.anew();
        a.fails(0, None);
        assert_eq!(a.not_before, ADDRESS_AGAIN_MS);
    }
}
