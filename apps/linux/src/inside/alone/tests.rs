// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use std::cell::RefCell;
use std::collections::VecDeque;

use cbb_desk::api::{
    AwayServer, ClipMediaResult, ClipSendMediaResult, ClipSendResult, EngineBugAnswer, EngineStatusResult,
    HostBugOutboxResult, StateGet, host_bug_outbox_result::Post,
};
use cbb_desk::system::System;

use super::*;
use crate::fakes::{FakeEngine, FakeSystem, Folder};
use crate::testing::{log, until, wait};

/// A computer whose clipboard and network are the test's.
struct Fake {
    folder: Folder,
    last: Cell<u32>,
    holds: RefCell<Option<Item>>,
    wrote: RefCell<Vec<Item>>,
    cleared: Cell<u32>,
    posted: RefCell<Vec<String>>,
    answers: RefCell<VecDeque<Result<Vec<u8>, String>>>,
}

impl Around for Fake {
    fn read(&self) -> Later<Option<Item>> {
        Box::pin(std::future::ready(self.holds.borrow().clone()))
    }

    fn write(&self, item: Item) {
        self.wrote.borrow_mut().push(item);
    }

    fn clear_if_unchanged(&self) {
        self.cleared.set(self.cleared.get() + 1);
    }

    fn has_camera(&self) -> bool {
        FakeSystem::new().has_camera()
    }

    fn new_folder(&self) -> std::io::Result<PathBuf> {
        self.last.set(self.last.get() + 1);
        let folder = self.folder.join(self.last.get().to_string());
        std::fs::create_dir_all(&folder).map(|()| folder)
    }

    fn model(&self) -> String {
        "PC".into()
    }

    fn version(&self) -> String {
        "0.7.0".into()
    }

    fn post(&self, url: String, body: Vec<u8>) -> Later<Result<Vec<u8>, String>> {
        self.posted.borrow_mut().push(format!("{url} {}", String::from_utf8_lossy(&body)));
        Box::pin(std::future::ready(self.answers.borrow_mut().pop_front().expect("an answer")))
    }
}

struct Tried {
    alone: Alone,
    inner: Rc<FakeEngine>,
    around: Rc<Fake>,
    lines: Rc<RefCell<Vec<String>>>,
    outbox: Rc<RefCell<HostBugOutboxResult>>,
    place: Rc<Cell<u64>>,
}

fn group(off: bool) -> AppState {
    AppState {
        engine: Some(EngineStatusResult { group: "g".into(), ..EngineStatusResult::default() }),
        standing: Some(Standing { sync_off: off, ..Standing::default() }),
        ..AppState::default()
    }
}

fn place(place: u64) -> Option<Copy> {
    Some(Copy { place, ..Copy::default() })
}

impl Tried {
    async fn new() -> Tried {
        let (log, lines) = log();
        let inner = FakeEngine::new(AppState::default());
        let around = Rc::new(Fake {
            folder: Folder::new(),
            last: Cell::default(),
            holds: RefCell::default(),
            wrote: RefCell::default(),
            cleared: Cell::default(),
            posted: RefCell::default(),
            answers: RefCell::default(),
        });
        let (outbox, places): (Rc<RefCell<HostBugOutboxResult>>, _) = (Rc::default(), Rc::new(Cell::new(10)));
        let (out, next) = (outbox.clone(), places.clone());
        let sends = move || {
            next.set(next.get() + 1);
            place(next.get())
        };
        inner.answer(move |op| {
            Some(Ok(match op {
                Op::HostBugOutbox(_) => R::HostBugOutbox(out.borrow().clone()),
                Op::ClipSend(_) => R::ClipSend(ClipSendResult { copy: sends() }),
                Op::ClipSendMedia(_) => R::ClipSendMedia(ClipSendMediaResult { copy: sends() }),
                _ => return None,
            }))
        });
        let alone = Alone::new(inner.clone(), around.clone(), log);
        alone.start(Box::new(|_| {}));
        let it = Tried { alone, inner, around, lines, outbox, place: places };
        // At its start the engine hears of the computer, and the reports of the last time go.
        it.asked(2).await;
        assert!(matches!(
            it.inner.asked.borrow()[..],
            [Op::HostAbilities(HostAbilities { camera: true, .. }), Op::HostBugOutbox(_)]
        ));
        // A group that opens sleeps until the app says that it is there, which is once.
        it.says(group(false)).await;
        it.says(group(false)).await;
        assert!(matches!(it.inner.asked.borrow()[2..], [Op::HostResume(_)]));
        it.inner.asked.borrow_mut().clear();
        it
    }

    /// Everything that can go on without waiting does.
    async fn rest(&self) {
        for _ in 0..10 {
            glib::timeout_future(Duration::ZERO).await;
        }
    }

    async fn asked(&self, times: usize) {
        until("the operations", || self.inner.asked.borrow().len() == times).await;
    }

    async fn says(&self, state: AppState) {
        self.inner.says(state);
        self.rest().await;
    }

    async fn comes(&self, copy: Copy) {
        self.inner.event(event::Event::ClipArrived(copy));
        self.rest().await;
    }

    /// The one operation after a copy of the person.
    async fn copies(&self, item: Item) -> Op {
        self.inner.asked.borrow_mut().clear();
        self.around.holds.replace(Some(item));
        self.alone.copied();
        self.asked(1).await;
        self.inner.asked.borrow()[0].clone()
    }

    fn no_folders(&self) -> bool {
        std::fs::read_dir(&*self.around.folder).unwrap().next().is_none()
    }
}

fn text(text: &str) -> Item {
    Item { text: text.into(), ..Item::default() }
}

fn copy(kind: CopyKind, place: u64) -> Copy {
    Copy { kind: kind as i32, text: "x".into(), place, ..Copy::default() }
}

#[test]
fn a_copy_goes_to_the_group() {
    wait(async {
        let it = Tried::new().await;
        assert!(matches!(it.copies(text("hello")).await, Op::ClipSend(c) if c.text == "hello" && !c.secret));
        let Op::ClipSendMedia(c) = it.copies(Item { html: "<b>bold</b>".into(), ..text("bold") }).await else {
            panic!()
        };
        let part = &c.parts[0];
        assert_eq!(
            (&c.text[..], &part.r#type[..], &part.data[..], &part.file[..]),
            ("bold", HTML, &b"<b>bold</b>"[..], "")
        );
        let image = Item { image: Some((vec![1, 2, 3], "image/png".into())), ..Item::default() };
        let Op::ClipSendMedia(c) = it.copies(image).await else { panic!() };
        assert_eq!((&c.parts[0].path[..], c.parts[0].size), ("image.png", 3));
        // A big one goes by a file, which is there while it is read and then no more.
        let size = Rc::new(Cell::new(0));
        let sizes = size.clone();
        it.inner.answer(move |op| {
            if let Op::ClipSendMedia(c) = op {
                sizes.set(std::fs::read(&c.parts[0].file).unwrap().len());
            }
            Some(Ok(R::ClipSendMedia(ClipSendMediaResult::default())))
        });
        it.copies(Item { image: Some((vec![0; 3 << 20], "image/bmp".into())), ..Item::default() }).await;
        until("the end of the file", || it.no_folders()).await;
        assert_eq!(size.get(), 3 << 20);
        assert!(it.lines.borrow().is_empty());
    });
}

/// What a password manager marked, an empty clipboard, and all of it while sync is off or there is no group.
#[test]
fn what_stays_on_this_computer() {
    wait(async {
        let it = Tried::new().await;
        let copies = async |item: Option<Item>| {
            it.around.holds.replace(item);
            it.alone.copied();
            it.rest().await;
        };
        copies(Some(Item { secret: true, ..text("password") })).await;
        copies(Some(text(""))).await;
        copies(None).await;
        it.says(group(true)).await;
        copies(Some(text("off"))).await;
        it.comes(copy(CopyKind::Text, 99)).await;
        it.says(AppState::default()).await;
        copies(Some(text("alone"))).await;
        assert!(it.inner.asked.borrow().is_empty() && it.around.wrote.borrow().is_empty());
    });
}

#[test]
fn a_copy_that_came_goes_into_the_clipboard() {
    wait(async {
        let it = Tried::new().await;
        it.comes(Copy { id: vec![7], text: "from the Mac".into(), ..copy(CopyKind::Text, 20) }).await;
        assert_eq!(*it.around.wrote.borrow(), [text("from the Mac")]);
        assert!(matches!(&it.inner.asked.borrow()[..], [Op::ClipTook(t)] if t.copy == [7]));
        // An older one, one that this device may not read, and files do not.
        it.comes(copy(CopyKind::Text, 19)).await;
        it.comes(Copy { unread: true, ..copy(CopyKind::Text, 21) }).await;
        it.comes(copy(CopyKind::Files, 22)).await;
        it.comes(copy(CopyKind::SecretHidden, 23)).await;
        // One that this computer sent meanwhile is newer.
        it.place.set(29);
        it.copies(text("mine")).await;
        it.comes(copy(CopyKind::Text, 25)).await;
        assert_eq!(it.around.wrote.borrow().len(), 1);
        // The engine says too when sync goes off.
        it.inner.event(event::Event::ClipStanding(Standing { sync_off: true, ..Standing::default() }));
        it.comes(copy(CopyKind::Text, 40)).await;
        assert_eq!(it.around.wrote.borrow().len(), 1);
    });
}

#[test]
fn a_secret_leaves_the_clipboard_when_its_time_ends() {
    wait(async {
        let it = Tried::new().await;
        let secret = |place, ttl_ms, age_ms| Copy { ttl_ms, age_ms, ..copy(CopyKind::Secret, place) };
        it.comes(secret(20, 0, 0)).await;
        assert_eq!(*it.around.wrote.borrow(), [Item { secret: true, ..text("x") }]);
        assert!(it.alone.0.expiry.borrow().is_some());
        // A newer copy takes its place, and nothing clears that one.
        it.comes(copy(CopyKind::Text, 21)).await;
        assert!(it.alone.0.expiry.borrow().is_none());
        it.comes(secret(22, 1000, 5000)).await;
        assert_eq!(it.around.cleared.get(), 0);
        until("the end of the secret", || it.around.cleared.get() == 1).await;
    });
}

#[test]
fn a_picture_and_a_formatting_come() {
    wait(async {
        let it = Tried::new().await;
        let parts: Rc<RefCell<Option<MediaPart>>> = Rc::default();
        let gives = parts.clone();
        it.inner.answer(move |op| {
            let Op::ClipMedia(m) = op else { return None };
            let Some(mut part) = gives.borrow().clone() else {
                return Some(Err(Failure::new("clip/gone", api::error::Kind::Failed, "gone", "")));
            };
            if !part.file.is_empty() {
                std::fs::create_dir_all(&m.into).unwrap();
                part.file = Path::new(&m.into).join("0").to_string_lossy().into_owned();
                std::fs::write(&part.file, [9, 8]).unwrap();
            }
            Some(Ok(R::ClipMedia(ClipMediaResult { parts: vec![part] })))
        });
        let media =
            |place| Copy { media: vec![MediaPart::default()], text: "words".into(), ..copy(CopyKind::Media, place) };
        let wrote = |count: usize| it.around.wrote.borrow().get(count - 1).cloned();
        parts.replace(Some(MediaPart { r#type: "image/png".into(), file: "0".into(), ..MediaPart::default() }));
        it.comes(media(20)).await;
        until("the picture", || wrote(1).is_some()).await;
        assert_eq!(wrote(1), Some(Item { image: Some((vec![9, 8], "image/png".into())), ..text("words") }));
        let html = MediaPart { r#type: HTML.into(), data: b"<i>words</i>".to_vec(), ..MediaPart::default() };
        parts.replace(Some(html));
        it.comes(media(21)).await;
        assert_eq!(wrote(2), Some(Item { html: "<i>words</i>".into(), ..text("words") }));
        // The text alone when the rest is of no kind that goes there, or does not come.
        parts.replace(Some(MediaPart { r#type: "application/x-odd".into(), ..MediaPart::default() }));
        it.comes(media(22)).await;
        assert_eq!(wrote(3), Some(text("words")));
        parts.replace(None);
        it.comes(media(23)).await;
        assert_eq!(wrote(4), Some(text("words")));
        assert!(it.lines.borrow()[0].contains("the formatting of a copy: clip/gone"));
        it.comes(Copy { text: String::new(), ..media(24) }).await;
        assert!(wrote(5).is_none() && it.no_folders());
    });
}

#[test]
fn what_the_system_says_goes_to_the_engine() {
    wait(async {
        let it = Tried::new().await;
        it.alone.sleeps(true);
        it.alone.sleeps(false);
        it.alone.network_changed();
        it.asked(4).await;
        let asked = it.inner.asked.borrow().iter().map(|op| format!("{op:?}")).collect::<Vec<_>>().join(" ");
        for op in ["HostPause", "HostResume", "HostNetwork", "HostBugOutbox"] {
            assert!(asked.contains(op), "{asked}");
        }
        it.says(AppState::default()).await;
        it.alone.sleeps(true);
        it.rest().await;
        assert_eq!(it.inner.asked.borrow().len(), 4);
        it.says(group(false)).await;
        it.inner.answer(|_| Some(Err(Failure::other_answer("odd"))));
        it.alone.sleeps(true);
        until("a line", || !it.lines.borrow().is_empty()).await;
        assert!(it.lines.borrow()[0].contains("the sleep: ") && it.lines.borrow()[0].contains("odd"));
    });
}

#[test]
fn what_the_app_asks_goes_through() {
    wait(async {
        let it = Tried::new().await;
        it.inner.state.replace(group(true));
        let call = |op| it.alone.call(Request { op: Some(op), ..Request::default() });
        call(Op::AwayServer(AwayServer::default())).await.unwrap();
        // The answer of the state says how things stand.
        call(Op::StateGet(StateGet {})).await.unwrap();
        assert!(it.alone.0.standing.borrow().sync_off);
        assert_eq!(it.inner.asked.borrow().len(), 2);
    });
}

#[test]
fn a_report_goes_only_after_the_yes_of_the_person() {
    wait(async {
        let it = Tried::new().await;
        let bug = api::Error { code: "engine/panic".into(), details: "line 7".into(), ..api::Error::default() };
        it.inner.event(event::Event::EngineBug(bug));
        it.asked(2).await;
        let Op::EngineBugReport(report) = it.inner.asked.borrow()[0].clone() else { panic!("no report") };
        assert_eq!((&report.kind[..], &report.model[..], &report.build[..]), ("panic", "PC", "0.7.0"));
        assert_eq!(report.error.unwrap().code, "engine/panic");
        assert!(it.around.posted.borrow().is_empty());

        let post = |n: u32, body: &str| Post {
            fingerprint: format!("f{n}"),
            url: format!("https://bugs.example/{n}"),
            body: body.as_bytes().to_vec(),
            ..Post::default()
        };
        it.outbox.borrow_mut().posts = vec![post(1, "{}"), post(2, "[]"), post(3, "3")];
        let answers = [Ok(br#"{"fixed_in":"0.7.1"}"#.to_vec()), Err("no network".into()), Ok(b"what?".to_vec())];
        it.around.answers.borrow_mut().extend(answers);
        let yes = Op::EngineBugAnswer(EngineBugAnswer { allow: true, ..EngineBugAnswer::default() });
        it.alone.call(Request { op: Some(yes), ..Request::default() }).await.unwrap();
        let sent = || {
            it.inner.of(|op| match op {
                Op::HostBugSent(s) => Some((s.ok, s.fixed_in.clone())),
                _ => None,
            })
        };
        until("the posts", || sent().len() == 3).await;
        assert_eq!(sent(), [(true, "0.7.1".into()), (false, String::new()), (true, String::new())]);
        assert_eq!(it.around.posted.borrow()[1], "https://bugs.example/2 []");
        assert!(it.lines.borrow().iter().any(|l| l.contains("did not go: no network")));
    });
}
