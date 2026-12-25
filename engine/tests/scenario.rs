// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The app scenario's rows (docs/scenario.md) on the app's state: the fake
//! engine behind a keeper, as an app sees it through the dispatcher. Each
//! test carries the row it checks in its name. The tests wait for the
//! state's revisions, never for a fixed time, except where they check that
//! nothing more comes.

use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use cbb_api::v1::{self as api, pending::Stage, request::Op, response::Result as R};
use cbb_engine::fake::Fake;
use cbb_engine::state::{Stateful, Timing};
use cbb_engine::{API, Dispatcher, Engine, Events};

const MAC: [u8; 16] = [2; 16];
const OFFICE: [u8; 16] = [3; 16];

/// How long a test waits for a state at most.
const PATIENCE: Duration = Duration::from_secs(10);

fn timing() -> Timing {
    Timing {
        offline: Duration::from_millis(300),
        internet: Duration::from_millis(100),
        hub: Duration::from_millis(200),
        merge: Duration::from_millis(20),
        pending: Duration::from_secs(5),
    }
}

#[derive(Default)]
struct Seen {
    states: Vec<api::AppState>,
}

struct App {
    d: Arc<Dispatcher>,
    fake: Arc<Fake>,
    seen: Arc<(Mutex<Seen>, Condvar)>,
}

impl App {
    fn new(scenario: &str, os: &str) -> App {
        App::with(scenario, os, timing())
    }

    fn with(scenario: &str, os: &str, timing: Timing) -> App {
        let seen: Arc<(Mutex<Seen>, Condvar)> = Arc::default();
        let s = seen.clone();
        let sink: Events = Arc::new(move |e: api::Event| {
            if let Some(api::event::Event::StateChanged(st)) = e.event {
                s.0.lock().unwrap().states.push(st);
                s.1.notify_all();
            }
        });
        let cfg = api::engine_config::Fake { scenario: scenario.into(), step_ms: 0 };
        let fake = Arc::new(Fake::new(&cfg, "This phone", os, sink.clone()).expect("scenario"));
        let engine: Arc<dyn Engine> = Arc::new(Stateful::new(fake.clone(), sink, timing));
        let d = Arc::new(Dispatcher::new(engine, api::ErrorMode::Debug, Arc::new(|_: &str| {})));
        let app = App { d, fake, seen };
        app.until(|_| true);
        app
    }

    fn call(&self, op: Op) -> Result<R, api::Error> {
        call(&self.d, op)
    }

    /// Runs an operation on a thread of its own, as an app does while its
    /// screen draws the state.
    fn start(&self, op: Op) -> std::thread::JoinHandle<Result<R, api::Error>> {
        let d = self.d.clone();
        std::thread::spawn(move || call(&d, op))
    }

    fn last(&self) -> api::AppState {
        self.seen.0.lock().unwrap().states.last().cloned().expect("a state")
    }

    fn count(&self) -> usize {
        self.seen.0.lock().unwrap().states.len()
    }

    /// The first state from now on (the last one sent included) for which
    /// `want` holds.
    fn until(&self, want: impl Fn(&api::AppState) -> bool) -> api::AppState {
        let (m, cv) = &*self.seen;
        let mut g = m.lock().unwrap();
        let deadline = std::time::Instant::now() + PATIENCE;
        loop {
            if let Some(s) = g.states.last().filter(|s| want(s)) {
                return s.clone();
            }
            let left = deadline.saturating_duration_since(std::time::Instant::now());
            assert!(!left.is_zero(), "no such state came; the last: {:#?}", g.states.last());
            g = cv.wait_timeout(g, left).unwrap().0;
        }
    }

    /// The states sent from the `from`th on.
    fn since(&self, from: usize) -> Vec<api::AppState> {
        self.seen.0.lock().unwrap().states[from..].to_vec()
    }

    /// Checks that no revision comes for `quiet`.
    fn settled(&self, quiet: Duration) {
        let n = self.count();
        std::thread::sleep(quiet);
        assert_eq!(self.count(), n, "revisions came with nothing changing: {:#?}", self.since(n));
    }
}

fn call(d: &Dispatcher, op: Op) -> Result<R, api::Error> {
    match d.call(api::Request { api: API, id: 1, op: Some(op), ..Default::default() }).result.expect("a result") {
        R::Error(e) => Err(e),
        other => Ok(other),
    }
}

fn device<'a>(s: &'a api::AppState, id: &[u8]) -> Option<&'a api::Device> {
    s.devices.iter().find(|d| d.id == id)
}

fn hub(s: &api::AppState, id: &[u8]) -> bool {
    device(s, id).is_some_and(|d| d.relay || d.hub_rank > 0)
}

fn allowed(s: &api::AppState, id: &[u8], action: &str) -> Option<(bool, String)> {
    let can = s.can.as_ref()?.devices.iter().find(|c| c.device == id)?;
    can.actions.iter().find(|a| a.action == action).map(|a| (a.allowed, a.why.clone()))
}

fn serve(on: bool) -> Op {
    Op::AwayServe(api::AwayServe { device: MAC.to_vec(), on, force: !on, ..Default::default() })
}

fn notice<'a>(s: &'a api::AppState, kind: &str) -> Option<&'a api::Notice> {
    s.notices.iter().find(|n| n.kind == kind)
}

#[test]
fn state_watch_answers_the_state_and_its_epoch() {
    let app = App::new("root", "ios");
    let Ok(R::State(s)) = app.call(Op::StateWatch(api::StateWatch::default())) else { panic!("no state") };
    assert!(s.revision >= 1 && s.epoch != 0);
    assert_eq!(s.group.as_ref().map(|g| g.group.is_empty()), Some(false));
    assert_eq!(s.devices.len(), 3);
    let Ok(R::State(again)) = app.call(Op::StateGet(api::StateGet {})) else { panic!("no state") };
    assert_eq!((again.epoch, again.revision), (s.epoch, s.revision));
}

#[test]
fn the_state_comes_to_rest() {
    let app = App::new("root", "ios");
    app.settled(Duration::from_secs(1));
}

#[test]
fn one_change_makes_one_revision() {
    let app = App::new("root", "ios");
    let n = app.count();
    let before = app.last().revision;
    app.fake.set_online(&OFFICE, true);
    let s = app.until(|s| device(s, &OFFICE).is_some_and(|d| d.online));
    assert_eq!(s.revision, before + 1);
    app.settled(Duration::from_millis(500));
    assert_eq!(app.count(), n + 1);
}

#[test]
fn st1_no_group_has_no_group_and_no_devices_to_act_on() {
    let app = App::new("no_group", "ios");
    let s = app.last();
    assert!(s.group.is_none() && s.devices.is_empty() && s.pending.is_empty());
    assert!(s.can.as_ref().is_some_and(|c| c.group.is_empty()));
}

#[test]
fn online_rule_offline_shows_after_the_delay_online_at_once() {
    let app = App::new("root", "ios");
    let n = app.count();
    app.fake.set_online(&MAC, false);
    let s = app.until(|s| device(s, &MAC).is_some_and(|d| !d.online));
    assert!(app.since(n).len() == 1, "offline came in one step: {:#?}", app.since(n));
    assert_ne!(device(&s, &MAC).map(|d| d.last_seen_ms), Some(0));
    app.fake.set_online(&MAC, true);
    app.until(|s| device(s, &MAC).is_some_and(|d| d.online));
}

#[test]
fn online_rule_a_short_drop_shows_nothing() {
    let app = App::with("root", "ios", Timing { offline: Duration::from_secs(5), ..timing() });
    let n = app.count();
    app.fake.set_online(&MAC, false);
    std::thread::sleep(Duration::from_millis(100));
    app.fake.set_online(&MAC, true);
    app.settled(Duration::from_millis(300));
    assert_eq!(app.count(), n, "a drop shorter than the delay showed: {:#?}", app.since(n));
}

#[test]
fn hub_rule_a_hub_that_stops_and_starts_again_by_itself_stays_a_hub() {
    let app = App::with("root", "ios", Timing { hub: Duration::from_secs(5), ..timing() });
    let n = app.count();
    assert!(hub(&app.last(), &MAC));
    app.fake.set_hub(&MAC, false);
    std::thread::sleep(Duration::from_millis(100));
    app.fake.set_hub(&MAC, true);
    app.settled(Duration::from_millis(300));
    assert!(app.since(n).iter().all(|s| hub(s, &MAC)));
}

fn stage(s: &api::AppState, id: &[u8]) -> api::HubStage {
    device(s, id).map_or(api::HubStage::Unspecified, |d| d.hub_stage())
}

#[test]
fn hub_rule_a_hubs_steps_show_as_starting_serving_and_moving() {
    let app = App::with("root", "ios", Timing { hub: Duration::from_secs(5), ..timing() });
    assert_eq!(stage(&app.last(), &MAC), api::HubStage::Serving);
    // Asked to stop: moving until it answers, not "no hub".
    app.fake.hold_answers();
    let call = app.start(serve(false));
    app.until(|s| stage(s, &MAC) == api::HubStage::Moving);
    app.fake.answer_now(true);
    assert!(call.join().unwrap().is_ok());
    app.until(|s| stage(s, &MAC) == api::HubStage::NoHub);
    // Asked to be a hub: starting until it answers.
    app.fake.set_online(&OFFICE, true);
    app.until(|s| device(s, &OFFICE).is_some_and(|d| d.online));
    app.fake.hold_answers();
    let office = Op::AwayServe(api::AwayServe { device: OFFICE.to_vec(), on: true, ..Default::default() });
    let call = app.start(office);
    app.until(|s| stage(s, &OFFICE) == api::HubStage::Starting);
    app.fake.answer_now(true);
    assert!(call.join().unwrap().is_ok());
    app.until(|s| stage(s, &OFFICE) == api::HubStage::Serving);
}

#[test]
fn dc9_stop_hub_waits_for_the_answer_then_shows_no_hub() {
    let app = App::new("root", "ios");
    app.fake.hold_answers();
    let n = app.count();
    let call = app.start(serve(false));
    let s = app.until(|s| s.pending.iter().any(|p| p.action == "stop_hub"));
    let p = &s.pending[0];
    assert_eq!((p.device.as_slice(), p.stage, p.can_cancel), (&MAC[..], Stage::Sent as i32, true));
    // DC15: nothing else may be pressed on the device meanwhile, and the
    // engine refuses it.
    assert_eq!(allowed(&s, &MAC, "remove"), Some((false, "waiting".into())));
    assert_eq!(app.call(serve(false)).unwrap_err().code, "intent/waiting");
    app.fake.answer_now(true);
    assert!(call.join().unwrap().is_ok());
    let s = app.until(|s| s.pending.is_empty());
    assert!(!hub(&s, &MAC));
    assert_eq!(allowed(&s, &MAC, "make_hub"), Some((true, String::new())));
    // No step back: once it shows no hub, it stays so.
    let states = app.since(n);
    let first = states.iter().position(|s| !hub(s, &MAC)).unwrap();
    assert!(states[first..].iter().all(|s| !hub(s, &MAC)));
}

#[test]
fn dc8_make_hub_shows_a_hub_in_the_revision_the_waiting_ends() {
    let app = App::new("root", "ios");
    app.call(serve(false)).unwrap();
    app.until(|s| s.pending.is_empty() && !hub(s, &MAC));
    let n = app.count();
    app.call(serve(true)).unwrap();
    let s = app.until(|s| s.pending.is_empty() && hub(s, &MAC));
    assert!(app.since(n).iter().all(|st| !st.pending.is_empty() || hub(st, &MAC) == (st.revision >= s.revision)));
}

#[test]
fn dc13_a_refused_action_ends_with_a_notice_and_the_state_as_it_was() {
    let app = App::new("root", "ios");
    app.fake.hold_answers();
    let call = app.start(serve(false));
    app.until(|s| !s.pending.is_empty());
    app.fake.answer_now(false);
    assert!(call.join().unwrap().is_err());
    let s = app.until(|s| s.pending.is_empty() && notice(s, "action_refused").is_some());
    assert!(hub(&s, &MAC));
    let n = notice(&s, "action_refused").unwrap();
    assert_eq!(n.args.get("action").map(String::as_str), Some("stop_hub"));
    assert!(n.dismissable);
    // NT: the person closes it.
    app.call(Op::GroupDismiss(api::GroupDismiss { id: n.id.clone() })).unwrap();
    app.until(|s| notice(s, "action_refused").is_none());
}

#[test]
fn dc14_an_action_without_an_answer_ends_with_a_notice() {
    let app = App::with("root", "ios", Timing { pending: Duration::from_millis(300), ..timing() });
    app.fake.hold_answers();
    let call = app.start(serve(false));
    app.until(|s| !s.pending.is_empty());
    let s = app.until(|s| s.pending.is_empty());
    assert!(notice(&s, "action_no_answer").is_some());
    assert!(hub(&s, &MAC));
    app.fake.answer_now(false);
    let _ = call.join();
}

#[test]
fn dc20_cancel_before_the_answer_sends_the_reverse_after_it() {
    let app = App::new("root", "ios");
    app.fake.hold_answers();
    let n = app.count();
    let call = app.start(serve(false));
    let s = app.until(|s| !s.pending.is_empty());
    app.call(Op::IntentCancel(api::IntentCancel { id: s.pending[0].id.clone() })).unwrap();
    let s = app.until(|s| s.pending.first().is_some_and(|p| p.stage == Stage::Cancelling as i32));
    assert!(!s.pending[0].can_cancel);
    app.fake.answer_now(true);
    assert!(call.join().unwrap().is_ok());
    let s = app.until(|s| s.pending.is_empty());
    assert!(hub(&s, &MAC));
    // DC21: the screen kept what was all along.
    assert!(app.since(n).iter().all(|s| hub(s, &MAC)), "{:#?}", app.since(n));
    assert!(notice(&s, "action_refused").is_none());
}

#[test]
fn dc20_cancel_of_strict_networks_sets_the_hubs_tunnel_back() {
    // The hub this device goes through: how it hid its tunnel is in the
    // state, so the change of strict networks has a reverse.
    let app = App::new("root", "ios");
    app.call(Op::AwaySet(api::AwaySet { on: true, consent: true })).unwrap();
    app.until(|s| hub(s, &MAC) && s.internet.as_ref().is_some_and(|i| i.hub.as_ref().is_some_and(|h| h.id == MAC)));
    app.fake.hold_answers();
    let strict =
        api::AwayServe { device: MAC.to_vec(), on: true, keep: true, obfuscate_on: true, ..Default::default() };
    let call = app.start(Op::AwayServe(strict));
    let s = app.until(|s| s.pending.iter().any(|p| p.action == "strict_networks"));
    assert!(s.pending[0].can_cancel);
    app.call(Op::IntentCancel(api::IntentCancel { id: s.pending[0].id.clone() })).unwrap();
    app.fake.answer_now(true);
    assert!(call.join().unwrap().is_ok());
    let s = app.until(|s| s.pending.is_empty());
    assert!(!s.internet.unwrap().obfuscated, "the reverse turned AmneziaWG off again");
}

#[test]
fn dc20_cancel_of_an_action_the_device_did_not_do_sends_nothing() {
    let app = App::new("root", "ios");
    app.fake.hold_answers();
    let call = app.start(serve(false));
    let s = app.until(|s| !s.pending.is_empty());
    app.call(Op::IntentCancel(api::IntentCancel { id: s.pending[0].id.clone() })).unwrap();
    app.fake.answer_now(false);
    assert!(call.join().unwrap().is_err());
    let s = app.until(|s| s.pending.is_empty());
    assert!(hub(&s, &MAC) && s.notices.is_empty());
}

#[test]
fn dc20_an_action_without_a_reverse_cannot_be_cancelled() {
    let app = App::new("root", "ios");
    app.fake.hold_answers();
    let call = app.start(Op::MembersRemove(api::MembersRemove { device: MAC.to_vec(), ..Default::default() }));
    let s = app.until(|s| !s.pending.is_empty() || device(s, &MAC).is_none());
    if let Some(p) = s.pending.first() {
        assert!(!p.can_cancel);
        let e = app.call(Op::IntentCancel(api::IntentCancel { id: p.id.clone() })).unwrap_err();
        assert_eq!(e.code, "intent/no_cancel");
    }
    app.fake.answer_now(true);
    let _ = call.join();
    let e = app.call(Op::IntentCancel(api::IntentCancel { id: "i99".into() })).unwrap_err();
    assert_eq!(e.code, "intent/unknown");
}

#[test]
fn dc12_remove_ends_when_the_device_is_gone() {
    let app = App::new("root", "ios");
    app.call(Op::MembersRemove(api::MembersRemove { device: OFFICE.to_vec(), ..Default::default() })).unwrap();
    let s = app.until(|s| s.pending.is_empty() && device(s, &OFFICE).is_none());
    assert!(s.can.as_ref().unwrap().devices.iter().all(|c| c.device != OFFICE));
}

#[test]
fn dc6_dc7_make_and_take_admin() {
    let app = App::new("root", "ios");
    app.call(Op::AdminsTake(api::AdminsTake { device: MAC.to_vec() })).unwrap();
    let s = app.until(|s| s.pending.is_empty() && device(s, &MAC).is_some_and(|d| !d.admin));
    assert_eq!(allowed(&s, &MAC, "make_admin"), Some((true, String::new())));
    app.call(Op::AdminsMake(api::AdminsMake { device: MAC.to_vec() })).unwrap();
    app.until(|s| s.pending.is_empty() && device(s, &MAC).is_some_and(|d| d.admin));
}

#[test]
fn dc1_rename_another_device() {
    let app = App::new("root", "ios");
    let op = Op::DevicesDisplayName(api::DevicesDisplayName { device: MAC.to_vec(), name: "Studio".into() });
    app.call(op).unwrap();
    app.until(|s| s.pending.is_empty() && device(s, &MAC).is_some_and(|d| d.display_name == "Studio"));
}

/// On the core 0.6 a rename changes the device's own name: the intent ends
/// when the name shows, and the next action on the device is taken at once.
#[test]
fn dc1_a_rename_on_the_core_06_ends_with_the_new_name() {
    let app = App::new("root", "ios");
    app.fake.rename_as_core_06();
    let op = Op::DevicesDisplayName(api::DevicesDisplayName { device: MAC.to_vec(), name: "Studio".into() });
    app.call(op).unwrap();
    app.until(|s| s.pending.is_empty() && device(s, &MAC).is_some_and(|d| d.name == "Studio"));
    app.call(Op::MembersRemove(api::MembersRemove { device: MAC.to_vec(), ..Default::default() })).unwrap();
}

#[test]
fn hm11_mute_shows_at_once_and_goes_back_when_refused() {
    let app = App::new("root", "ios");
    app.fake.hold_answers();
    let mute = api::CommandSend {
        device: MAC.to_vec(),
        command: Some(api::command_send::Command::Mute(api::command_send::Mute { for_ms: 0 })),
    };
    let call = app.start(Op::CommandSend(mute));
    let muted = |s: &api::AppState| device(s, &MAC).and_then(|d| d.standing.as_ref()).is_some_and(|s| s.muted);
    let s = app.until(|s| !s.pending.is_empty());
    assert!(muted(&s));
    app.fake.answer_now(false);
    assert!(call.join().unwrap().is_err());
    let s = app.until(|s| s.pending.is_empty());
    assert!(!muted(&s) && notice(&s, "action_refused").is_some());
}

#[test]
fn mv8_a_new_main_device_starts_a_new_epoch_with_one_notice() {
    let app = App::new("member", "ios");
    let before = app.last();
    app.fake.move_root(&[1; 16]);
    let s = app.until(|s| s.epoch != before.epoch);
    assert_eq!(s.revision, 1);
    assert!(device(&s, &[1; 16]).is_some_and(|d| d.root));
    assert_eq!(s.notices.iter().filter(|n| n.kind == "root_changed").count(), 1);
    app.call(Op::GroupRootChangeSeen(api::GroupRootChangeSeen {})).unwrap();
    app.until(|s| notice(s, "root_changed").is_none());
}

#[test]
fn hm21_a_main_phone_renews_the_server_keys_when_due() {
    let app = App::new("root", "ios");
    assert!(app.last().duties.is_empty());
    app.fake.set_period_due(true);
    app.until(|s| s.duties == ["renew_server_keys"]);
    // A member phone has no such duty.
    let member = App::new("member", "ios");
    member.fake.set_period_due(true);
    let s = member.until(|s| s.internet.as_ref().is_some_and(|a| a.period_due));
    assert!(s.duties.is_empty());
}

#[test]
fn capabilities_come_from_the_device_and_the_host() {
    let app = App::new("root", "ios");
    let c = app.last().capabilities.unwrap();
    assert_eq!(c.kind, api::DeviceKind::Phone as i32);
    assert!(c.hardware_key && !c.camera && !c.may_hub);
    let abilities = api::HostAbilities { camera: true, push: true, push_allowed: false, paired_watch: true };
    app.call(Op::HostAbilities(abilities)).unwrap();
    app.until(|s| s.capabilities.as_ref().is_some_and(|c| c.camera && c.paired_watch && !c.push_allowed));
}

#[test]
fn hm21_the_entry_into_the_app_shows_in_the_state_with_the_duty() {
    // A root phone whose keys are due enters the app: the host does the
    // duty with the same check, and every client sees until when it holds.
    let app = App::new("root", "ios");
    app.fake.set_period_due(true);
    app.until(|s| s.duties.iter().any(|d| d == "renew_server_keys"));
    app.call(Op::HostEntered(api::HostEntered { until_ms: 1_000_000 })).unwrap();
    app.until(|s| s.entered_until_ms == 1_000_000);
}

#[test]
fn can_names_why_not() {
    let app = App::new("member", "ios");
    let s = app.last();
    assert_eq!(allowed(&s, &MAC, "remove"), Some((false, "rights".into())));
    assert_eq!(allowed(&s, &MAC, "paste"), Some((false, "off".into())));
    let group = &s.can.as_ref().unwrap().group;
    assert!(group.iter().any(|a| a.action == "add_device" && !a.allowed));
    let root = App::new("root", "ios");
    let group = root.last().can.unwrap().group;
    assert!(group.iter().all(|a| a.allowed), "{group:?}");
}

#[test]
fn lv2_lv3_the_main_device_closes_the_group_and_leaves_later() {
    let app = App::new("root", "ios");
    let close = |close| Op::GroupLeave(api::GroupLeave { close, ..Default::default() });
    app.call(close(true)).unwrap();
    let s = app.until(|s| s.group.as_ref().is_some_and(|g| g.halted));
    let can = s.can.as_ref().unwrap();
    assert!(can.group.iter().all(|a| !a.allowed), "a closed group changes no more: {:?}", can.group);
    assert_ne!(allowed(&s, &MAC, "remove").map(|a| a.0), Some(true));
    app.call(close(false)).unwrap();
    app.until(|s| s.group.is_none());
}

#[test]
fn the_size_of_a_state() {
    let app = App::new("root", "ios");
    let size = cbb_engine::state::size(&app.last());
    assert!(size < 4096, "{size} bytes");
}
