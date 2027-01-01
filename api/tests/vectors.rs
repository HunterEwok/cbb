// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The contract vectors in testdata/api/vectors.json: messages of every
//! section with their bytes. A client in any language decodes each and
//! encodes it back to the same bytes; a change of a field number or type
//! breaks a vector. `CBB_API_WRITE=1 cargo test -p cbb-api --test vectors`
//! writes the file from the cases below.

use cbb_api::v1::{self as api, event, request, response};
use prost::Message;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Serialize, Deserialize, PartialEq, Debug)]
struct Vector {
    name: String,
    /// "Request", "Response" or "Event".
    message: String,
    hex: String,
}

#[derive(Serialize, Deserialize)]
struct File {
    comment: String,
    vectors: Vec<Vector>,
}

enum Case {
    Request(api::Request),
    Response(api::Response),
    Event(api::Event),
}

fn req(id: u64, op: request::Op) -> Case {
    Case::Request(api::Request { api: cbb_api::API, id, op: Some(op), ..Default::default() })
}

fn resp(id: u64, result: response::Result) -> Case {
    Case::Response(api::Response { id, result: Some(result) })
}

fn ev(e: event::Event) -> Case {
    Case::Event(api::Event { event: Some(e) })
}

fn dev(n: u8, name: &str) -> api::DeviceRef {
    api::DeviceRef { id: vec![n; 16], name: name.into() }
}

fn cases() -> Vec<(&'static str, Case)> {
    use api::process_state::State;
    vec![
        (
            "engine.hello",
            req(
                1,
                request::Op::EngineHello(api::EngineHello {
                    app: "ios".into(),
                    app_version: "0.7.0".into(),
                    lang: "ru".into(),
                }),
            ),
        ),
        (
            "engine.hello answer",
            resp(
                1,
                response::Result::EngineHello(api::EngineHelloResult {
                    api: 1,
                    core: "0.6".into(),
                    place: "inapp".into(),
                    version: "0.7.0".into(),
                    core_version: "0.6.0".into(),
                    errors: api::ErrorMode::Release as i32,
                    capabilities: vec![
                        "media.send".into(),
                        "media.receive".into(),
                        "push".into(),
                        "group.admins".into(),
                    ],
                    in_group: true,
                    role: api::engine_hello_result::Role::Member as i32,
                }),
            ),
        ),
        ("clip.send", req(2, request::Op::ClipSend(api::ClipSend { text: "hello".into(), secret: false }))),
        ("clip.send secret", req(3, request::Op::ClipSend(api::ClipSend { text: "pa55word".into(), secret: true }))),
        (
            "clip.send_media",
            req(
                4,
                request::Op::ClipSendMedia(api::ClipSendMedia {
                    text: String::new(),
                    parts: vec![api::MediaPart {
                        r#type: "image/png".into(),
                        path: "shot.png".into(),
                        dir: false,
                        size: 2048,
                        file: "/tmp/shot.png".into(),
                        data: vec![],
                    }],
                    device: vec![],
                }),
            ),
        ),
        (
            "clip.send_media to a device",
            req(
                4,
                request::Op::ClipSendMedia(api::ClipSendMedia {
                    text: String::new(),
                    parts: vec![api::MediaPart { path: "Trip".into(), dir: true, ..Default::default() }],
                    device: vec![2; 32],
                }),
            ),
        ),
        (
            "clip.files answer",
            resp(
                5,
                response::Result::ClipFiles(api::ClipFilesResult {
                    files: vec![api::Files {
                        id: vec![9; 16],
                        origin: Some(dev(1, "Mac")),
                        parts: vec![api::MediaPart { path: "a.txt".into(), size: 3, ..Default::default() }],
                        time_ms: 1_800_000_000_000,
                    }],
                    moving: vec![api::FilesMoving {
                        id: vec![8; 16],
                        device: Some(dev(2, "Phone")),
                        incoming: true,
                        done: 5 << 20,
                        total: 6 << 20,
                    }],
                }),
            ),
        ),
        (
            "clip.current answer",
            resp(
                5,
                response::Result::ClipCurrent(api::ClipCurrentResult {
                    copy: Some(api::Copy {
                        id: vec![7; 32],
                        origin: Some(dev(1, "Mac")),
                        age_ms: 1500,
                        kind: api::CopyKind::Text as i32,
                        text: "hello".into(),
                        media: vec![],
                        unread: true,
                        ttl_ms: 300_000,
                        place: 0,
                    }),
                }),
            ),
        ),
        ("clip.current empty", resp(6, response::Result::ClipCurrent(api::ClipCurrentResult { copy: None }))),
        ("clip.sync off", req(7, request::Op::ClipSync(api::ClipSync { on: false, for_ms: 3_600_000 }))),
        (
            "devices.arrange new",
            req(
                8,
                request::Op::DevicesArrange(api::DevicesArrange {
                    op: Some(api::devices_arrange::Op::New(api::devices_arrange::New {
                        name: "Desk".into(),
                        devices: vec![vec![2; 16], vec![3; 16]],
                    })),
                }),
            ),
        ),
        (
            "devices.list answer",
            resp(
                9,
                response::Result::DevicesList(api::DevicesListResult {
                    devices: vec![api::Device {
                        id: vec![1; 16],
                        name: "Mac".into(),
                        kind: api::DeviceKind::Computer as i32,
                        os: "macos".into(),
                        online: true,
                        root: true,
                        rights: Some(api::Rights { read: true, publish: true, secrets: true }),
                        key: api::KeyLevel::KeyHardware as i32,
                        self_: true,
                        ..Default::default()
                    }],
                }),
            ),
        ),
        (
            "members.remove",
            req(10, request::Op::MembersRemove(api::MembersRemove { device: vec![4; 16], ..Default::default() })),
        ),
        (
            "members.remove several",
            req(
                10,
                request::Op::MembersRemove(api::MembersRemove {
                    device: vec![4; 16],
                    others: vec![vec![5; 16], vec![6; 16]],
                }),
            ),
        ),
        (
            "members.rights",
            req(
                11,
                request::Op::MembersRights(api::MembersRights {
                    device: vec![4; 16],
                    rights: Some(api::Rights { read: true, publish: false, secrets: false }),
                }),
            ),
        ),
        (
            "group.lifetimes",
            req(12, request::Op::GroupLifetimes(api::GroupLifetimes { copy_ms: Some(600_000), secret_ms: None })),
        ),
        (
            "members.keep_copy",
            req(13, request::Op::MembersKeepCopy(api::MembersKeepCopy { device: vec![5; 16], on: true })),
        ),
        (
            "recovery.erase",
            req(
                13,
                request::Op::RecoveryErase(api::RecoveryErase {
                    id: "former_recovery_key/05".into(),
                    card: Some(api::process_answer::Card { pin: "123456".into(), slot: 0x94, ..Default::default() }),
                }),
            ),
        ),
        ("admins.alone", req(13, request::Op::AdminsAlone(api::AdminsAlone { on: true }))),
        ("admins.ask_again", req(13, request::Op::AdminsAskAgain(api::AdminsAskAgain { device: vec![5; 16] }))),
        ("admins.make", req(13, request::Op::AdminsMake(api::AdminsMake { device: vec![5; 16] }))),
        (
            "command.send paste",
            req(
                14,
                request::Op::CommandSend(api::CommandSend {
                    device: vec![1; 16],
                    command: Some(api::command_send::Command::Paste(api::command_send::Paste {
                        what: Some(api::command_send::paste::What::Text("ls -la".into())),
                        secret: false,
                        r#type: false,
                        enter: true,
                    })),
                }),
            ),
        ),
        (
            "command.send refused",
            resp(
                14,
                response::Result::Error(api::Error {
                    code: "command/paste_off".into(),
                    kind: api::error::Kind::Refused as i32,
                    message: "Remote paste is off there.".into(),
                    details: "off since 9:00".into(),
                }),
            ),
        ),
        ("away.set", req(15, request::Op::AwaySet(api::AwaySet { on: true, consent: true }))),
        (
            "process.open join",
            req(
                16,
                request::Op::ProcessOpen(api::ProcessOpen {
                    kind: Some(api::process_open::Kind::Join(api::process_open::Join {
                        code: Some(api::process_open::join::Code::Digits("123456".into())),
                        name: "Pixel".into(),
                        consent: false,
                    })),
                    ..Default::default()
                }),
            ),
        ),
        (
            "process confirm",
            ev(event::Event::Process(api::ProcessState {
                process: "p1".into(),
                version: 3,
                state: Some(State::Confirm(api::process_state::Confirm {
                    name: "Pixel".into(),
                    fingerprint: "95033 69295 39689 82151 53342 19187".into(),
                    accepted_by: Some(dev(1, "Mac")),
                    key: api::KeyLevel::KeyFiles as i32,
                    kind: api::DeviceKind::Phone as i32,
                    then_alone: true,
                    agreed: true,
                })),
            })),
        ),
        (
            "process.answer confirm",
            req(
                17,
                request::Op::ProcessAnswer(api::ProcessAnswer {
                    process: "p1".into(),
                    answer: Some(api::process_answer::Answer::Confirm(true)),
                    version: 3,
                }),
            ),
        ),
        (
            "error refused",
            resp(
                18,
                response::Result::Error(api::Error {
                    code: "rights/not_root".into(),
                    kind: api::error::Kind::Refused as i32,
                    message: "Only the main device can do this.".into(),
                    details: String::new(),
                }),
            ),
        ),
        (
            "error unavailable",
            resp(
                19,
                response::Result::Error(api::Error {
                    code: "engine/unavailable".into(),
                    kind: api::error::Kind::Unavailable as i32,
                    message: "This device cannot do this.".into(),
                    details: "group.key_level needs the cpb core".into(),
                }),
            ),
        ),
        ("done", resp(20, response::Result::Done(api::Done {}))),
        (
            "clip arrived",
            ev(event::Event::ClipArrived(api::Copy {
                id: vec![8; 32],
                origin: Some(dev(2, "Pixel")),
                kind: api::CopyKind::Secret as i32,
                text: "pa55word".into(),
                ttl_ms: 60_000,
                place: 7,
                ..Default::default()
            })),
        ),
        (
            "standing muted",
            ev(event::Event::ClipStanding(api::Standing {
                sync_off: false,
                sync_off_until_ms: 0,
                muted: true,
                muted_until_ms: 0,
                by: Some(dev(1, "Mac")),
            })),
        ),
        ("host.pause", req(21, request::Op::HostPause(api::HostPause {}))),
        ("host.network", req(26, request::Op::HostNetwork(api::HostNetwork {}))),
        ("host.near", req(23, request::Op::HostNear(api::HostNear { devices: vec![vec![0x0a; 32]] }))),
        (
            "host.wire.open",
            req(
                27,
                request::Op::HostWireOpen(api::HostWireOpen {
                    wire: "watch 1".into(),
                    dials: api::host_wire_open::Dials::New as i32,
                }),
            ),
        ),
        (
            "process.open add_device of a watch",
            req(
                30,
                request::Op::ProcessOpen(api::ProcessOpen {
                    kind: Some(api::process_open::Kind::AddDevice(api::process_open::AddDevice {
                        joiner: "cbb://watch?AQ".into(),
                        carries: true,
                        ..Default::default()
                    })),
                    replaces: String::new(),
                }),
            ),
        ),
        (
            "host.wire.came",
            req(28, request::Op::HostWireCame(api::HostWireCame { wire: "watch 1".into(), bytes: vec![22, 3, 1] })),
        ),
        ("host.wire.took", req(29, request::Op::HostWireTook(api::HostWireTook { wire: "watch 1".into() }))),
        ("host.wire.close", req(30, request::Op::HostWireClose(api::HostWireClose { wire: "watch 1".into() }))),
        (
            "wire bytes",
            ev(event::Event::HostWire(api::HostWire {
                wire: "watch 1".into(),
                says: Some(api::host_wire::Says::Bytes(vec![22, 3, 3])),
            })),
        ),
        (
            "wire over",
            ev(event::Event::HostWire(api::HostWire {
                wire: "watch 1".into(),
                says: Some(api::host_wire::Says::Over(true)),
            })),
        ),
        ("host.listen answer", resp(22, response::Result::HostListen(api::HostListenResult { port: 7400 }))),
        ("state.watch", req(24, request::Op::StateWatch(api::StateWatch { have_epoch: 7, have_revision: 3 }))),
        ("intent.cancel", req(25, request::Op::IntentCancel(api::IntentCancel { id: "i1".into() }))),
        (
            "state changed",
            ev(event::Event::StateChanged(api::AppState {
                revision: 4,
                epoch: 7,
                devices: vec![api::Device {
                    id: vec![2; 16],
                    name: "Mac".into(),
                    online: true,
                    actions: vec!["take_admin".into()],
                    ..Default::default()
                }],
                pending: vec![api::Pending {
                    id: "i1".into(),
                    action: "make_admin".into(),
                    device: vec![2; 16],
                    since_ms: 1_700_000_000_000,
                    until_ms: 1_700_000_030_000,
                    stage: api::pending::Stage::Cancelling as i32,
                    can_cancel: true,
                }],
                can: Some(api::Can {
                    devices: vec![api::DeviceCan {
                        device: vec![2; 16],
                        actions: vec![api::Allowed {
                            action: "take_admin".into(),
                            allowed: false,
                            why: "waiting".into(),
                        }],
                    }],
                    group: vec![api::Allowed { action: "add_device".into(), allowed: true, why: String::new() }],
                }),
                ..Default::default()
            })),
        ),
    ]
}

fn bytes(c: &Case) -> (&'static str, Vec<u8>) {
    match c {
        Case::Request(m) => ("Request", m.encode_to_vec()),
        Case::Response(m) => ("Response", m.encode_to_vec()),
        Case::Event(m) => ("Event", m.encode_to_vec()),
    }
}

fn to_hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn from_hex(s: &str) -> Vec<u8> {
    assert!(s.len().is_multiple_of(2), "hex of odd length");
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).expect("hex")).collect()
}

fn path() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../testdata/api/vectors.json")
}

#[test]
fn vectors_match_the_cases() {
    let want: Vec<Vector> = cases()
        .iter()
        .map(|(name, c)| {
            let (message, b) = bytes(c);
            Vector { name: (*name).into(), message: message.into(), hex: to_hex(&b) }
        })
        .collect();
    if std::env::var_os("CBB_API_WRITE").is_some() {
        let file = File {
            comment: "Contract vectors of the app API (docs/api.md): each message's bytes. Decode, encode, compare. \
                      Written by api/tests/vectors.rs."
                .into(),
            vectors: want,
        };
        std::fs::write(path(), serde_json::to_string_pretty(&file).expect("json") + "\n").expect("write the vectors");
        return;
    }
    let have: File = serde_json::from_str(&std::fs::read_to_string(path()).expect("testdata/api/vectors.json"))
        .expect("vectors json");
    assert_eq!(have.vectors, want, "run CBB_API_WRITE=1 cargo test -p cbb-api --test vectors");
}

#[test]
fn every_vector_decodes_and_encodes_back() {
    if std::env::var_os("CBB_API_WRITE").is_some() {
        return; // the file is being written beside this test
    }
    let have: File = serde_json::from_str(&std::fs::read_to_string(path()).expect("testdata/api/vectors.json"))
        .expect("vectors json");
    assert!(!have.vectors.is_empty());
    for v in &have.vectors {
        let b = from_hex(&v.hex);
        let again = match v.message.as_str() {
            "Request" => api::Request::decode(b.as_slice()).map(|m| m.encode_to_vec()),
            "Response" => api::Response::decode(b.as_slice()).map(|m| m.encode_to_vec()),
            "Event" => api::Event::decode(b.as_slice()).map(|m| m.encode_to_vec()),
            other => panic!("{}: unknown message {other}", v.name),
        }
        .unwrap_or_else(|e| panic!("{}: {e}", v.name));
        assert_eq!(again, b, "{}: encodes back to other bytes", v.name);
    }
}

#[test]
fn an_unknown_field_is_skipped_not_refused() {
    // Protobuf's rule, which docs/api.md, "Compatibility", builds on: a field
    // newer than the engine is dropped, so a field that changes the meaning
    // of an operation comes only with a new operation or capability.
    let mut b =
        api::Request { api: 1, id: 9, op: Some(request::Op::ClipCurrent(api::ClipCurrent {})), ..Default::default() }
            .encode_to_vec();
    b.extend_from_slice(&[0xf8, 0xff, 0x03, 0x01]); // field 65535, varint 1
    let m = api::Request::decode(b.as_slice()).expect("decodes");
    assert_eq!(m.id, 9);
    assert!(matches!(m.op, Some(request::Op::ClipCurrent(_))));
}
