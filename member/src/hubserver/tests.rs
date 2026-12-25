// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use super::*;

/// A server at a socket and the service that connects to it, whom the system
/// tells apart by their users.
#[cfg(unix)]
mod at_a_socket {
    use std::sync::mpsc::{Receiver, Sender, channel};

    use cbb_core::cbor::{Value, decode};
    use cbb_mailbox::limits::Times;

    use super::*;
    use crate::hub;

    const LONG: Duration = Duration::from_secs(60);

    /// A server that waits at a socket for `only`; it ends with the tests.
    struct Waits {
        dir: PathBuf,
        refused: Receiver<String>,
    }

    impl Waits {
        fn new(name: &str, only: peer::Account) -> Waits {
            let dir = std::env::temp_dir().join(format!("cbb-hubserver-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(dir.join("own")).unwrap();
            let listener = listen(&dir.join("hub.sock")).unwrap();
            let (tell, refused): (Sender<String>, _) = channel();
            let folder = dir.join("own");
            std::thread::spawn(move || {
                let how = || How {
                    times: Some(Times::PAGE),
                    state_every: LONG,
                    debug: true,
                    clock: Arc::new(cbb_mailbox::clock::System),
                    log: Arc::new(|_| ()),
                    folder: Some(folder.clone()),
                    confine: false,
                };
                accept(&listener, &only, &how, &|e| drop(tell.send(e.for_log())));
            });
            Waits { dir, refused }
        }

        fn socket(&self) -> PathBuf {
            self.dir.join("hub.sock")
        }
    }

    impl Drop for Waits {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    fn start(listen: &str) -> Vec<u8> {
        of(1, 3, |e| e.uint(1).text(listen).uint(4).bytes(&[1; 32]).uint(5).uint(0))
    }

    fn kind(b: &[u8]) -> Option<u64> {
        decode(b).unwrap().get(0).and_then(Value::as_uint)
    }

    fn account(change: u32) -> peer::Account {
        let (one, _other) = UnixStream::pair().unwrap();
        peer::Account::of(peer::uid(&one).unwrap() + change)
    }

    #[test]
    fn the_service_connects_time_after_time() {
        let w = Waits::new("serves", account(0));
        let mut p = connect(&w.socket()).unwrap();
        p.input.write_all(&start("127.0.0.1:0")).unwrap();
        assert_eq!(kind(&frames::read(&mut p.output, 9999).unwrap().unwrap()), Some(3));
        assert!(w.dir.join("own").join("cert.der").is_file());
        // Its input ends, and then it does.
        drop(p.input);
        assert_eq!(frames::read(&mut p.output, 9999).unwrap(), None);
        drop(p.output);
        assert_eq!((p.end)(LONG), "its own log says why");
        // The next connection is served too, and this one goes wrong.
        let mut p = connect(&w.socket()).unwrap();
        p.input.write_all(&start("nowhere")).unwrap();
        assert_eq!(kind(&frames::read(&mut p.output, 9999).unwrap().unwrap()), Some(6));
        assert_eq!((p.end)(Duration::ZERO), "it did not end by itself");
        // The group is left.
        erase(&w.socket()).unwrap();
        assert_eq!(std::fs::read_dir(w.dir.join("own")).unwrap().count(), 0);
        std::fs::remove_dir(w.dir.join("own")).unwrap();
        assert!(erase(&w.socket()).unwrap_err().to_string().contains("its own log says why"));
        assert!(w.refused.try_recv().is_err());
    }

    /// The hub over that socket: what it kept goes with the group.
    #[test]
    fn a_hub_with_a_server_apart() {
        let w = Waits::new("hub", account(0));
        let state = w.dir.join("state");
        std::fs::create_dir(&state).unwrap();
        let (tell, news) = channel();
        let runs = hub::server(Some(w.socket()));
        let hub = hub::Hub::new(&state, runs, Arc::new(|_| ()), Box::new(move |n| drop(tell.send(n))));
        assert!(hub.apart());
        let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        let addrs = vec![format!("192.0.2.7:{port}")];
        hub.serve(&cbb_api::v1::AwayServe { on: true, addrs, ..Default::default() }).unwrap();
        let serving = || match news.recv_timeout(LONG).unwrap() {
            hub::News::Serving(there, _, entry) => (there.key.unwrap(), entry),
            hub::News::Error => panic!("{:?}", hub.error()),
        };
        hub.entry(Some([1; 32]));
        let (key, entry) = serving();
        assert_eq!(entry, [1; 32]);
        // Another run has the same key.
        hub.entry(None);
        hub.entry(Some([2; 32]));
        assert_eq!(serving(), (key, [2; 32]));
        assert!(!state.join("hub").exists());
        hub.erase().unwrap();
        assert_eq!(std::fs::read_dir(w.dir.join("own")).unwrap().count(), 0);
    }

    #[test]
    fn another_user_is_refused() {
        let w = Waits::new("refuses", account(1));
        let mut p = connect(&w.socket()).unwrap();
        // It may be gone before this arrives.
        let _ = p.input.write_all(&start("127.0.0.1:0"));
        assert!(matches!(frames::read(&mut p.output, 9999), Ok(None) | Err(_)));
        assert!(w.refused.recv_timeout(LONG).unwrap().contains("another user"));
        assert!(erase(&w.socket()).is_err());
        assert!(w.refused.recv_timeout(LONG).unwrap().contains("another user"));
        assert_eq!(std::fs::read_dir(w.dir.join("own")).unwrap().count(), 0, "it heard nothing of what they said");
    }
}

#[test]
fn nobody_waits_there() {
    let none = std::env::temp_dir().join("cbb-hubserver-none").join("hub.sock");
    let e = connect(&none).err().unwrap();
    assert!(e.to_string().contains("hub.sock"), "{e}");
    assert!(listen(&none).unwrap_err().for_log().contains("cannot listen at"));
}

#[test]
fn what_the_command_takes() {
    let of = |a: &[&str]| parse(&a.iter().map(ToString::to_string).collect::<Vec<_>>());
    assert_eq!(of(&[]).unwrap(), Args::default());
    let all = of(&["-for", "cbb", "-socket", "/run/s", "--dir", "/var/d", "-log", "/var/l"]).unwrap();
    let at = |p: &str| Some(PathBuf::from(p));
    let want = Args { user: Some("cbb".into()), socket: at("/run/s"), folder: at("/var/d"), log: at("/var/l") };
    assert_eq!(all, want);
    for (args, why) in [
        (&["-for"][..], "-for needs a value"),
        (&["-socket", "/run/s", "-dir", "/var/d"], "-socket needs -for and -dir"),
        (&["-socket", "/run/s", "-for", "cbb"], "-socket needs -for and -dir"),
        (&["now"], "unknown argument"),
    ] {
        assert!(of(args).unwrap_err().for_log().contains(why), "{args:?}");
    }
    let e = command(&["-for".into(), "no such user".into(), "-dir".into(), "/".into()]).unwrap_err();
    assert!(e.for_log().contains("no user \"no such user\""), "{}", e.for_log());
}
