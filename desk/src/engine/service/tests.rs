// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use std::os::unix::net::UnixListener;
use std::sync::mpsc;

use super::*;
use crate::api::{AdminsAlone, AppState, Done, EngineHello, EngineHelloResult, Error, Event, GroupLeave, event};
use crate::engine::ask;
use crate::testing::{Folder, wait};

/// A service of the test's own on a socket in a folder of its own.
pub struct Fake {
    pub socket: PathBuf,
    _folder: Folder,
}

impl Fake {
    /// `serve` runs for each connection, which closes after it.
    pub fn new(serve: impl Fn(UnixStream) + Send + Sync + 'static) -> Fake {
        let folder = Folder::new();
        let socket = folder.join("s");
        let listener = UnixListener::bind(&socket).unwrap();
        let serve = Arc::new(serve);
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let serve = serve.clone();
                std::thread::spawn(move || serve(stream.unwrap()));
            }
        });
        Fake { socket, _folder: folder }
    }

    /// One that answers each request.
    fn of(answers: impl Fn(&Request) -> R + Send + Sync + 'static) -> (Fake, Arc<Mutex<Vec<Request>>>) {
        let asked: Arc<Mutex<Vec<Request>>> = Arc::default();
        let keeps = asked.clone();
        let fake = Fake::new(move |mut stream| {
            let Ok(Some(frame)) = read_frame(&mut stream) else { return };
            let request = Request::decode(&frame[..]).unwrap();
            let answer = Response { id: request.id, result: Some(answers(&request)) };
            keeps.lock().unwrap().push(request);
            _ = write_frame(&mut stream, &answer.encode_to_vec());
        });
        (fake, asked)
    }

    pub fn engine(&self) -> ServiceEngine {
        ServiceEngine::new(self.socket.clone())
    }
}

fn refused(code: &str) -> R {
    R::Error(Error { code: code.into(), kind: Kind::Refused as i32, message: "no".into(), details: String::new() })
}

fn hello() -> Op {
    Op::EngineHello(EngineHello::default())
}

fn change() -> Op {
    Op::AdminsAlone(AdminsAlone { on: true })
}

/// What became of the operation, in a word for the test.
fn end(engine: &ServiceEngine, op: Op) -> String {
    match wait(ask(engine, op)) {
        Ok(_) => "done".into(),
        Err(Failure::Engine(e)) => e.code,
        Err(Failure::Away(why, _)) => format!("{why:?}"),
        Err(other) => format!("{other:?}"),
    }
}

#[test]
fn a_read_needs_no_yes() {
    let version = || EngineHelloResult { version: "1.2.3".into(), ..Default::default() };
    let (service, asked) = Fake::of(move |_| R::EngineHello(version()));
    let Ok(R::EngineHello(hello_)) = wait(ask(&service.engine(), hello())) else { panic!("no answer") };
    assert_eq!(hello_.version, "1.2.3");
    let asked = asked.lock().unwrap();
    assert_eq!((asked.len(), asked[0].api, &*asked[0].auth), (1, cbb_api::API, ""));
}

/// The service names the way of asking the person; here it is polkit's, which asks about this process.
#[test]
fn a_change_says_which_process_polkit_asks_about() {
    let how = Arc::new(Mutex::new("process"));
    let says = how.clone();
    let (service, asked) = Fake::of(move |r| match r.op {
        Some(Op::HostAdminConfirm(_)) => R::HostAdminConfirm(api::HostAdminConfirmResult {
            answer: (*says.lock().unwrap()).into(),
            ..Default::default()
        }),
        _ => R::Done(Done {}),
    });
    let engine = service.engine();
    assert_eq!(end(&engine, change()), "done");
    let stat = std::fs::read_to_string("/proc/self/stat").unwrap();
    {
        let asked = asked.lock().unwrap();
        let Some(Op::HostAdminConfirm(first)) = &asked[0].op else { panic!("it did not ask first") };
        assert_eq!(Request::decode(&first.request[..]).unwrap().op, Some(change()));
        assert!(asked[1].auth.parse::<u64>().is_ok() && stat.contains(&format!(" {} ", asked[1].auth)));
    }
    for (way, goes) in [("none", "done"), ("kept", "done"), ("sign", "host/authorize")] {
        *how.lock().unwrap() = way;
        assert_eq!(end(&engine, change()), goes, "{way}");
    }
    let asked = asked.lock().unwrap();
    assert_eq!((asked.len(), &*asked.last().unwrap().auth), (7, ""));
}

#[test]
fn what_the_service_refuses() {
    let code = Arc::new(Mutex::new("rights/admin"));
    let says = code.clone();
    let (service, _) = Fake::of(move |r| match r.op {
        Some(Op::HostAdminConfirm(_)) => {
            R::HostAdminConfirm(api::HostAdminConfirmResult { answer: "none".into(), ..Default::default() })
        }
        _ => refused(*says.lock().unwrap()),
    });
    let engine = service.engine();
    assert_eq!(end(&engine, Op::GroupLeave(GroupLeave::default())), "rights/admin");
    // The person closed polkit's question.
    *code.lock().unwrap() = "owner/declined";
    assert_eq!(end(&engine, Op::GroupLeave(GroupLeave::default())), "Cancelled");
    let (odd, _) = Fake::of(|_| R::Done(Done {}));
    assert_eq!(end(&odd.engine(), change()), "engine/answer");
    assert!(matches!(wait(engine.call(Request::default())), Err(Failure::Engine(e)) if e.code == "engine/answer"));
}

#[test]
fn a_service_that_is_not_there_or_breaks() {
    assert_eq!(end(&ServiceEngine::new("/nowhere/at/all".into()), hello()), "NotRunning");
    assert_eq!(end(&ServiceEngine::new("x".repeat(500).into()), hello()), "NotRunning");
    // It closes at once, within the length, within a frame, sends one that is
    // too long or empty, and no message.
    let answers: [&[u8]; 6] =
        [&[], &[0, 0], &[0, 0, 0, 9, 1], &[0x7f, 0, 0, 0], &[0; 4], &[0, 0, 0, 3, 0xff, 0xff, 0xff]];
    for answer in answers {
        let service = Fake::new(move |mut stream| {
            _ = read_frame(&mut stream);
            _ = stream.write_all(answer);
        });
        assert_eq!(end(&service.engine(), hello()), "Broken", "{answer:?}");
    }
}

#[test]
fn a_socket_that_this_user_may_not_open() {
    let denied = std::io::Error::from(ErrorKind::PermissionDenied);
    assert!(matches!(away(Path::new("/run/s"), &denied), Failure::Away(Away::Denied, m) if m.starts_with("/run/s: ")));
    let late = std::io::Error::from(ErrorKind::WouldBlock);
    assert!(matches!(broken(late), Failure::Away(Away::Broken, m) if m == "no answer in time"));
}

#[test]
fn only_what_waits_for_the_person_may_take_long() {
    assert!(patience(&hello()).is_some());
    assert!(patience(&Op::ProcessNext(Default::default())).is_none());
    assert!(patience(&Op::GroupLeave(GroupLeave::default())).is_none());
    assert!(!reads(&Op::CommandSend(Default::default())));
}

#[test]
fn the_events_come_again_after_the_service_went() {
    let times = AtomicU32::new(0);
    let service = Fake::new(move |mut stream| {
        let request = Request::decode(&read_frame(&mut stream).unwrap().unwrap()[..]).unwrap();
        assert!(matches!(request.op, Some(Op::EventsSubscribe(_))));
        let time = times.fetch_add(1, Relaxed) + 1;
        let state = AppState { revision: time.into(), ..Default::default() };
        let event = Event { event: Some(event::Event::StateChanged(state)) };
        let yes = Response { id: request.id, result: Some(R::Done(Done {})) };
        _ = write_frame(&mut stream, &yes.encode_to_vec());
        _ = write_frame(&mut stream, &event.encode_to_vec());
        match time {
            1 => {}
            // No event.
            2 => _ = write_frame(&mut stream, &[0xff; 3]),
            // This one stays.
            _ => _ = stream.read(&mut [0]),
        }
    });
    let (tell, told) = mpsc::channel();
    let engine = ServiceEngine::pausing(service.socket.clone(), Duration::from_millis(5));
    let says = Mutex::new(tell);
    engine.start(Box::new(move |one| _ = says.lock().unwrap().send(one)));
    let next = || match told.recv_timeout(Duration::from_secs(20)).unwrap() {
        Says::Back => "back".to_owned(),
        Says::Gone(why) => format!("gone {}", why.is_some()),
        Says::Came(e) => match e.event {
            Some(event::Event::StateChanged(s)) => format!("state {}", s.revision),
            _ => "another event".into(),
        },
    };
    let all: Vec<String> = (0..8).map(|_| next()).collect();
    assert_eq!(all, ["back", "state 1", "gone false", "back", "state 2", "gone true", "back", "state 3"]);
    drop(engine);
    // Nothing follows, and the thread of the events ends.
    assert!(matches!(told.recv_timeout(Duration::from_secs(20)), Err(mpsc::RecvTimeoutError::Disconnected)));
}

#[test]
fn a_service_that_does_not_come_is_looked_for_again() {
    let (tell, told) = mpsc::channel();
    let says = Mutex::new(tell);
    let engine = ServiceEngine::pausing("/nowhere".into(), Duration::from_millis(1));
    engine.start(Box::new(move |one| _ = says.lock().unwrap().send(one)));
    for _ in 0..3 {
        let one = told.recv_timeout(Duration::from_secs(20)).unwrap();
        assert!(matches!(one, Says::Gone(Some(Failure::Away(Away::NotRunning, _)))));
    }
}

#[test]
fn the_socket_is_where_the_service_listens() {
    if std::env::var_os("CBB_SOCKET").is_none() {
        assert!(default_socket().ends_with("run/cbb/control.sock"));
    }
}
