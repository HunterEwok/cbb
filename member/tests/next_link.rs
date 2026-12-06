// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! `cbb next link` as a program: this test plays the Next's driver and its
//! ESP8266 on the link's standard input and output, with the frames written
//! out again here from the description in docs/roadmap.md, and the ESP's
//! connection a real one to an echo server, so a member's bytes go through
//! the link to the peer and back.

#[path = "common/bin.rs"]
mod bin;

use std::io::{BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

const START: u8 = 0x7E;

fn frame(kind: u8, data: &[u8]) -> Vec<u8> {
    let mut out = vec![START];
    let mut sum = kind.wrapping_add(data.len() as u8);
    let mut put = |b: u8| {
        out.push(b);
        if b == START {
            out.push(START);
        }
    };
    put(kind);
    put(data.len() as u8);
    for &b in data {
        sum = sum.wrapping_add(b);
        put(b);
    }
    put(sum);
    out
}

/// Reads one frame (no lost bytes on a pipe) and counts the wire bytes.
fn read_frame(r: &mut impl Read, taken: &mut u16) -> (u8, Vec<u8>) {
    let mut byte = || {
        let mut b = [0u8];
        r.read_exact(&mut b).expect("the link closed its output");
        *taken = taken.wrapping_add(1);
        b[0]
    };
    while byte() != START {}
    let mut unstuff = || {
        let b = byte();
        if b == START {
            assert_eq!(byte(), START, "a single start byte inside a frame");
        }
        b
    };
    let kind = unstuff();
    let len = unstuff() as usize;
    let data: Vec<u8> = (0..len).map(|_| unstuff()).collect();
    let sum = data.iter().fold(kind.wrapping_add(len as u8), |s, &b| s.wrapping_add(b));
    assert_eq!(unstuff(), sum, "the frame's sum");
    (kind, data)
}

#[test]
fn bytes_through_the_esp_and_back() {
    let echo = TcpListener::bind("127.0.0.1:0").unwrap();
    let echo_port = echo.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for s in echo.incoming().flatten() {
            let mut w = s.try_clone().unwrap();
            std::io::copy(&mut &s, &mut w).ok();
        }
    });
    // A free port for the link's own.
    let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let mut child = Command::new(bin::cbb())
        .env("CBB_LANG", "en")
        .args(["next", "link", "-to", &format!("127.0.0.1:{echo_port}"), "-port", &port.to_string()])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut to_link = child.stdin.take().unwrap();
    let mut from_link = BufReader::new(child.stdout.take().unwrap());
    // The link's line once the UART is raw; .cbb turns the driver on only
    // then, so the driver never counts it.
    let mut ready = [0u8; 9];
    from_link.read_exact(&mut ready).unwrap();
    assert_eq!(&ready, b"CBBLINK\r\n");
    to_link.write_all(&frame(b'H', b"test driver")).unwrap();

    // The fake ESP: AT lines in, answers out; its connection 0 is a real
    // socket to the echo server, whose bytes come back as +IPD.
    let (tx, rx) = mpsc::channel::<Vec<u8>>();
    // The link's frames come through a thread, so that a wait for one can
    // end: the link refuses the member's connection when it takes it before
    // the ESP's last answer, and then the member dials again.
    let (frames_tx, frames) = mpsc::channel::<(u8, Vec<u8>, u16)>();
    std::thread::spawn(move || {
        let mut taken = 0u16;
        loop {
            let (kind, data) = read_frame(&mut from_link, &mut taken);
            if frames_tx.send((kind, data, taken)).is_err() {
                break;
            }
        }
    });
    let mut esp_in = Vec::new();
    let mut peer: Option<TcpStream> = None;
    let mut sending: Option<usize> = None;
    let mut member: Option<TcpStream> = None;
    let mut mux = false;
    let mut got = Vec::new();
    let dial = |member: &mut Option<TcpStream>| {
        let mut m = TcpStream::connect(("127.0.0.1", port)).unwrap();
        m.write_all(b"ping").unwrap();
        m.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        *member = Some(m);
    };
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    while got.len() < 4 {
        assert!(std::time::Instant::now() < deadline, "no echo through the link; got {got:?}");
        let (kind, data, taken) = match frames.recv_timeout(Duration::from_millis(200)) {
            Ok(f) => f,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                // A member's connection the link closed is dialled again.
                let closed = member.as_ref().is_some_and(|m| {
                    m.set_nonblocking(true).unwrap();
                    let closed = matches!(m.peek(&mut [0u8]), Ok(0));
                    m.set_nonblocking(false).unwrap();
                    closed
                });
                if closed && peer.is_none() {
                    dial(&mut member);
                }
                continue;
            }
            Err(e) => panic!("the link's output: {e}"),
        };
        assert_eq!(kind, b'e');
        to_link.write_all(&frame(b'A', &taken.to_le_bytes())).unwrap();
        esp_in.extend(data);
        let mut answers = Vec::new();
        loop {
            if let Some(n) = sending {
                if esp_in.len() < n {
                    break;
                }
                let bytes: Vec<u8> = esp_in.drain(..n).collect();
                peer.as_mut().unwrap().write_all(&bytes).unwrap();
                sending = None;
                answers.extend_from_slice(b"\r\nSEND OK\r\n");
                continue;
            }
            let Some(end) = esp_in.windows(2).position(|w| w == b"\r\n") else { break };
            let line = String::from_utf8(esp_in.drain(..end + 2).take(end).collect()).unwrap();
            if let Some(rest) = line.strip_prefix("AT+CIPSTART=4,\"TCP\",\"127.0.0.1\",") {
                let p: u16 = rest.parse().unwrap();
                let s = TcpStream::connect(("127.0.0.1", p)).unwrap();
                let (mut r, tx) = (s.try_clone().unwrap(), tx.clone());
                std::thread::spawn(move || {
                    let mut buf = [0u8; 256];
                    while let Ok(n @ 1..) = r.read(&mut buf) {
                        tx.send(buf[..n].to_vec()).ok();
                    }
                });
                peer = Some(s);
                answers.extend_from_slice(b"4,CONNECT\r\n\r\nOK\r\n");
            } else if let Some(n) = line.strip_prefix("AT+CIPSEND=4,") {
                sending = Some(n.parse().unwrap());
                answers.extend_from_slice(b"\r\nOK\r\n> ");
            } else {
                mux |= line == "AT+CIPMUX=1";
                answers.extend_from_slice(b"\r\nOK\r\n");
            }
        }
        if !answers.is_empty() {
            to_link.write_all(&frame(b'E', &answers)).unwrap();
        }
        // Once the ESP is set up, the member dials the link's port.
        if member.is_none() && mux {
            dial(&mut member);
        }
        let sent = answers.windows(7).any(|w| w == b"SEND OK");
        if sent {
            let b = rx.recv_timeout(Duration::from_secs(5)).expect("the echo");
            let mut ipd = format!("\r\n+IPD,4,{}:", b.len()).into_bytes();
            ipd.extend(b);
            to_link.write_all(&frame(b'E', &ipd)).unwrap();
            let m = member.as_mut().unwrap();
            let mut buf = [0u8; 16];
            let n = m.read(&mut buf).expect("the echo through the link");
            got.extend_from_slice(&buf[..n]);
        }
    }
    assert_eq!(got, b"ping");
    to_link.write_all(&frame(b'Q', b"")).unwrap();
    let status = child.wait().unwrap();
    assert!(status.success());
}

/// `.cbb paste` and `.cbb copy` while the network runs (docs/roadmap.md,
/// cbb.drv 0.2): the driver types the command line in a CBB_OUT frame and
/// the link runs `cbb next` as NextPi's shell would, with the command's
/// input from the frames that follow; its output and the shell's prompt
/// come back in CBB_IN frames. Here no service runs, so each says so on
/// its status line.
#[test]
fn cbbs_commands_through_the_driver() {
    let dir = std::env::temp_dir().join(format!("cbb-next-link-cmd-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let mut child = Command::new(bin::cbb())
        .env("CBB_LANG", "en")
        .env("CBB_STATE", dir.join("state"))
        .env("CBB_SOCKET", dir.join("none.sock"))
        .args(["next", "link", "-to", "127.0.0.1:9", "-port", &port.to_string()])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut to_link = child.stdin.take().unwrap();
    let mut from_link = BufReader::new(child.stdout.take().unwrap());
    let mut ready = [0u8; 9];
    from_link.read_exact(&mut ready).unwrap();
    assert_eq!(&ready, b"CBBLINK\r\n");
    to_link.write_all(&frame(b'H', b"cbb.drv 0.2")).unwrap();
    let (frames_tx, frames) = mpsc::channel::<(u8, Vec<u8>, u16)>();
    std::thread::spawn(move || {
        let mut taken = 0u16;
        loop {
            let (kind, data) = read_frame(&mut from_link, &mut taken);
            if frames_tx.send((kind, data, taken)).is_err() {
                break;
            }
        }
    });
    // What the command wrote, up to the shell's prompt; every frame is
    // acknowledged, as the driver does.
    let output = |to_link: &mut std::process::ChildStdin| -> String {
        let mut got = Vec::new();
        let deadline = std::time::Instant::now() + Duration::from_secs(60);
        while !got.ends_with(b"SUP>") {
            let left = deadline.saturating_duration_since(std::time::Instant::now());
            let (kind, data, taken) = frames.recv_timeout(left).expect("the command's output");
            to_link.write_all(&frame(b'A', &taken.to_le_bytes())).unwrap();
            if kind == b'c' {
                got.extend(data);
            }
        }
        String::from_utf8_lossy(&got).into_owned()
    };
    to_link.write_all(&frame(b'C', b"cbb next paste -max 64\n")).unwrap();
    let out = output(&mut to_link);
    assert!(out.starts_with("CBBERR ") && out.ends_with("\r\r\nSUP>"), "{out:?}");
    to_link.write_all(&frame(b'C', b"cbb next copy 5 3610a686\n")).unwrap();
    to_link.write_all(&frame(b'C', b"hello")).unwrap();
    let out = output(&mut to_link);
    assert!(out.contains("CBBERR ") && out.ends_with("SUP>"), "{out:?}");
    to_link.write_all(&frame(b'C', b"ls\n")).unwrap();
    let out = output(&mut to_link);
    assert!(out.starts_with("CBBERR the network runs only cbb next paste, image and copy"), "{out:?}");
    to_link.write_all(&frame(b'Q', b"")).unwrap();
    assert!(child.wait().unwrap().success());
    let _ = std::fs::remove_dir_all(&dir);
}

/// A fake service on a control socket for the link: it answers every
/// request, and to the Next's watch it sends an image's arrival and a text
/// to type; what it was asked goes to got.
#[cfg(unix)]
fn fake_service(sock: &std::path::Path, got: mpsc::Sender<serde_json::Value>) {
    // The admin socket beside it takes the requests only root may make.
    for path in [sock.to_path_buf(), sock.with_file_name("admin.sock")] {
        let l = std::os::unix::net::UnixListener::bind(path).unwrap();
        let got = got.clone();
        std::thread::spawn(move || {
            for conn in l.incoming() {
                let Ok(conn) = conn else { return };
                let got = got.clone();
                std::thread::spawn(move || answer_link(conn, got));
            }
        });
    }
}

/// Answers one connection of the link as fake_service does.
#[cfg(unix)]
fn answer_link(conn: std::os::unix::net::UnixStream, got: mpsc::Sender<serde_json::Value>) {
    use std::io::BufRead;
    let mut w = conn.try_clone().unwrap();
    let mut r = BufReader::new(conn);
    loop {
        let mut line = String::new();
        if r.read_line(&mut line).unwrap_or(0) == 0 {
            return;
        }
        let Ok(h) = serde_json::from_str::<serde_json::Value>(&line) else { return };
        let mut body = vec![0u8; h["len"].as_u64().unwrap_or(0) as usize];
        if r.read_exact(&mut body).is_err() {
            return;
        }
        let answer: &[u8] = match h["op"].as_str().unwrap_or("") {
            "watch" => b"{\"ok\":{}}\n{\"op\":\"write\",\"args\":{\"kind\":\"media\"},\"seq\":1}\n{\"op\":\"inject\",\"args\":{\"method\":\"type\",\"enter\":true},\"seq\":2,\"len\":2}\nhi",
            "paste_media" => b"{\"error\":\"the group holds no copy\",\"done\":true}\n",
            "injected" => b"",
            _ => b"{\"ok\":{},\"done\":true}\n",
        };
        let _ = got.send(h);
        if w.write_all(answer).is_err() {
            return;
        }
    }
}

/// The link's own flags: -log keeps what it does, -trace the ESP's bytes,
/// -udp a UDP port for the tunnel, -paste the Next's remote paste, which it
/// sets once the service answers; the Next's target types what the group
/// pastes, and an image's arrival makes the image for the Next. An empty
/// CBB_OUT frame stops the command that runs.
#[cfg(unix)]
#[test]
fn the_links_flags_and_the_next_as_a_paste_target() {
    let dir = std::env::temp_dir().join(format!("cbb-next-link-flags-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let sock = dir.join("control.sock");
    let (got_tx, got) = mpsc::channel();
    fake_service(&sock, got_tx);
    let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let udp = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    let udp_port = udp.local_addr().unwrap().port();
    drop(udp);
    let log = dir.join("link.log");
    let mut child = Command::new(bin::cbb())
        .env("CBB_LANG", "en")
        .env("CBB_STATE", dir.join("state"))
        .env("CBB_SOCKET", &sock)
        .args(["next", "link", "-to", "127.0.0.1:9", "-port", &port.to_string(), "-trace", "-zone", "+01:00"])
        .args(["-log", log.to_str().unwrap(), "-udp", &format!("{udp_port}:127.0.0.1:9"), "-paste", "on-enter"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut to_link = child.stdin.take().unwrap();
    let mut from_link = BufReader::new(child.stdout.take().unwrap());
    let mut ready = [0u8; 9];
    from_link.read_exact(&mut ready).unwrap();
    assert_eq!(&ready, b"CBBLINK\r\n");
    to_link.write_all(&frame(b'H', b"cbb.drv 0.2")).unwrap();
    // A clock that is no date: the service starts after its wait instead.
    to_link.write_all(&frame(b'T', &[0, 0, 0, 0])).unwrap();
    let (frames_tx, frames) = mpsc::channel::<(u8, Vec<u8>, u16)>();
    std::thread::spawn(move || {
        let mut taken = 0u16;
        loop {
            let (kind, data) = read_frame(&mut from_link, &mut taken);
            if frames_tx.send((kind, data, taken)).is_err() {
                break;
            }
        }
    });
    // A datagram for the tunnel comes to the link's UDP port.
    let sender = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    sender.send_to(b"tunnel", ("127.0.0.1", udp_port)).unwrap();
    // The Next's target watches, types the pasted text with Enter, and
    // asks for the image that arrived.
    let mut ops = Vec::new();
    let deadline = std::time::Instant::now() + Duration::from_secs(60);
    while !(ops.contains(&"paste_receive".to_string())
        && ops.contains(&"injected".to_string())
        && ops.contains(&"paste_media".to_string()))
    {
        let left = deadline.saturating_duration_since(std::time::Instant::now());
        let h: serde_json::Value = got.recv_timeout(left).unwrap_or_else(|_| panic!("asked only {ops:?}"));
        let op = h["op"].as_str().unwrap_or("").to_string();
        match op.as_str() {
            "watch" => assert_eq!(h["args"]["inject"], "next", "{h}"),
            "injected" => {
                assert_eq!(h["seq"], 2, "{h}");
                assert!(h["args"].get("error").is_none_or(|e| e == ""), "{h}");
            }
            "paste_receive" => {
                assert_eq!(h["args"]["name"], "on", "{h}");
                assert_eq!(h["args"]["enter"], true, "{h}");
            }
            _ => {}
        }
        ops.push(op);
    }
    // The pasted text goes to the Next as keys, Enter after it.
    let keys = (0..200).find_map(|_| {
        let (kind, data, taken) = frames.recv_timeout(Duration::from_secs(30)).expect("the keys");
        to_link.write_all(&frame(b'A', &taken.to_le_bytes())).unwrap();
        (kind == b'K').then_some(data)
    });
    assert_eq!(keys.as_deref(), Some(&b"hi\r"[..]));
    // A command that waits for its input stops on an empty frame, and no
    // prompt follows it.
    to_link.write_all(&frame(b'C', b"cbb next copy 5 3610a686\n")).unwrap();
    std::thread::sleep(Duration::from_millis(500));
    to_link.write_all(&frame(b'C', b"")).unwrap();
    std::thread::sleep(Duration::from_millis(500));
    to_link.write_all(&frame(b'Q', b"")).unwrap();
    assert!(child.wait().unwrap().success());
    let logged = std::fs::read_to_string(&log).unwrap();
    for want in [
        "the Next's driver: cbb.drv 0.2",
        "the Next's clock gave no valid time",
        "remote paste is on here (enter true)",
        "no image for the Next: the group holds no copy",
    ] {
        assert!(logged.contains(want), "{want:?} not in {logged}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}
