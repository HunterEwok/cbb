// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use super::*;

fn state(screen: bool, exchange: bool) -> State {
    State { screen, exchange, ..Default::default() }
}

#[test]
fn the_phone_does_nothing_with_its_exchange_off_and_is_found_only_on_the_screen() {
    for (screen, exchange, goes_on, does) in [
        (true, true, false, Does::Serve),
        (true, true, true, Does::Serve),
        (true, false, false, Does::Nothing),
        (true, false, true, Does::Nothing),
        (false, true, false, Does::Nothing),
        (false, true, true, Does::Search),
        (false, false, true, Does::Nothing),
    ] {
        let s = state(screen, exchange);
        assert_eq!(s.wants(goes_on), does, "{screen} {exchange} {goes_on}");
        assert_eq!(s.connects(goes_on), does != Does::Nothing, "{screen} {exchange} {goes_on}");
    }
}

#[test]
fn a_connection_comes_only_from_the_phones_own_networks() {
    let four = |ip: [u8; 4], port: u16| SocketAddr::from((ip, port));
    let six = |ip: [u8; 4], port: u16| SocketAddr::from((std::net::Ipv4Addr::from(ip).to_ipv6_mapped(), port));
    let own = Own::default();
    *lock(&own.0) = vec![[192, 168, 1, 5].into()];
    let gate = OwnNetworks { own: own.clone(), anywhere: false };
    assert!(gate.takes(four([192, 168, 1, 5], 1), four([192, 168, 1, 9], 2)));
    assert!(gate.takes(six([192, 168, 1, 5], 1), six([192, 168, 1, 9], 2)));
    // The mobile network gives private addresses as well.
    assert!(!gate.takes(four([10, 20, 0, 7], 1), four([10, 20, 0, 8], 2)));
    assert!(!gate.takes(four([192, 168, 1, 5], 1), four([203, 0, 113, 5], 2)));
    assert!(gate.takes(four([127, 0, 0, 1], 1), four([127, 0, 0, 1], 2)));
    let anywhere = OwnNetworks { own, anywhere: true };
    assert!(anywhere.takes(four([10, 20, 0, 7], 1), four([10, 20, 0, 8], 2)));
}

impl Near {
    /// Tells, also once this is gone, whether the thread is.
    pub(in crate::engine) fn ends(&self) -> impl Fn() -> bool + use<> {
        let shared = Arc::downgrade(&self.0);
        move || shared.strong_count() == 0
    }
}

impl Own {
    /// Tells whether the phone and its way on the network are gone, which
    /// have this too.
    pub(in crate::engine) fn is_last(&self) -> bool {
        Arc::strong_count(&self.0) == 1
    }
}

/// Miri takes minutes to make the certificate of a port.
const PATIENCE: Duration = Duration::from_secs(if cfg!(miri) { 1200 } else { 20 });

fn until(what: &str, mut ok: impl FnMut() -> bool) {
    let end = Instant::now() + PATIENCE;
    while !ok() {
        assert!(Instant::now() < end, "{what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// The networks of the computer of the test, or one for a computer without any.
fn networks() -> Vec<Interface> {
    let real = (System::PHONE.networks)();
    if real.is_empty() { at_home() } else { real }
}

/// The port of a real phone's thread follows the screen and the switch.
#[test]
fn the_port_closes_with_the_screen_and_with_the_exchange() -> std::io::Result<()> {
    let log: Log = Arc::new(|l: &str| println!("{l}"));
    let start = Instant::now();
    let clock = Arc::new(move || start.elapsed().as_millis() as u64);
    let own = Own::default();
    let gate = OwnNetworks { own: own.clone(), anywhere: false };
    let lan = Lan::new(clock, Arc::new(|| {}), Box::new(gate), log.clone())?;
    let system = System { networks, ..System::PHONE };
    let near = Near::start(lan.clone(), own.clone(), false, system, log)?;
    assert!(!near.exchanges(true), "connections while not on the screen");
    std::thread::sleep(STEP * 2);
    assert_eq!(lan.port(), None, "not on the screen yet");
    assert!(near.on_screen(true));
    until("no port on the screen", || lan.port().is_some());
    assert!(!lock(&own.0).is_empty());
    assert!(!near.exchanges(false), "connections with the exchange off");
    until("a port with the exchange off", || lan.port().is_none());
    assert!(lock(&own.0).is_empty(), "the phone looks where it is with the exchange off");
    assert!(!near.on_screen(true), "the screen brings connections with the exchange off");
    assert!(near.exchanges(true));
    until("no port with the exchange on again", || lan.port().is_some());
    let port = lan.port();
    near.moved();
    until("the thread does not hear of another network", || !lock(&near.0.state).moved);
    assert_eq!(lan.port(), port, "the same port on another network");
    // Once it is told, all of it is over.
    assert!(!near.on_screen(false));
    assert_eq!(lan.port(), None);
    assert!(lock(&own.0).is_empty());
    assert!(near.on_screen(true));
    until("no port on the screen again", || lan.port().is_some());
    let over = near.ends();
    drop(near);
    until("the thread goes on", over);
    assert_eq!(lan.port(), None);
    // Nothing of the way goes on either, once it is closed.
    lan.close();
    drop(lan);
    until("a thread of the way goes on", || own.is_last());
    Ok(())
}
