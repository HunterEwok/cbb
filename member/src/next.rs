// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The front end for the ZX Spectrum Next. On the Accelerated Next, cbb runs
//! on the Raspberry Pi wired to the Next's second UART, and the Next's
//! `.cbb` dot command types `cbb next ...` at NextPi's shell on that UART.
//! These commands answer in frames the Z80 can read without a parser: lines
//! end in CR, texts are in the Spectrum character set and come with their
//! length and CRC-32, and every answer ends in one status line, `CBBOK` or
//! `CBBERR <message>`. The format is in member/README.md, "ZX Spectrum
//! Next".

use std::io::{Read, Write};

use cbb_core::clip;

use crate::error::{Context, Error, Result};
use crate::{Global, control, request};

pub(crate) const USAGE: &str = cbb_core::en!(
    "usage: cbb next paste [-max bytes] | image [-mode auto|lo|hi] [-tape] | speed <baud> <bytes> | speed-in <baud> <bytes> | copy [-hidden] <len> <crc32> | check-list <file> | link -to host:port [-port port] [-serve esp-port:local-port] [-zone +hh:mm] [-join code] [-log file] [-trace]"
);

/// How long copy waits for the next byte from the Next.
const READ_TIMEOUT_DECISECONDS: u8 = 100;

/// Runs a `next` command and writes its status line; the exit code is 0 on
/// CBBOK and 1 on CBBERR.
pub fn run(g: &Global, args: &[String]) -> i32 {
    let res = match args.first().map(String::as_str) {
        Some("paste") => paste(g, &args[1..]),
        Some("copy") => copy(g, &args[1..]),
        Some("image") => image(g, &args[1..]),
        #[cfg(unix)]
        Some("speed") => speed(&args[1..]),
        #[cfg(unix)]
        Some("speed-in") => speed_in(&args[1..]),
        Some("check-list") => check_list(&args[1..], &mut std::io::stdout()),
        // The link answers in frames, not in a status line.
        #[cfg(unix)]
        Some("link") => {
            return match crate::nextlink::link::run(g, &args[1..]) {
                Ok(()) => 0,
                Err(e) => {
                    // In the user's language, as every other command's.
                    eprintln!("cbb: {}", crate::l10n::error_text(&e));
                    1
                }
            };
        }
        _ => Err(Error::msg(USAGE)),
    };
    let mut out = std::io::stdout();
    let line = match res {
        Ok(()) => "CBBOK\r".to_string(),
        Err(e) => format!("CBBERR {}\r", status_text(&e.for_user())),
    };
    out.write_all(line.as_bytes()).ok();
    out.flush().ok();
    if line.starts_with("CBBOK") { 0 } else { 1 }
}

/// The largest file check-list reads: keys.json and zxnext.json, each up
/// to the size of any release file.
const MAX_CHECK_LIST: u64 = 2 * cbb_core::release::MAX_FILE as u64;

/// `.cbb update`'s check of the site's list for a newer CBB (apps/zxnext,
/// docs/protocol.md section 16, "Where the files are"): the file
/// holds keys.json and zxnext.json, a line each, as cbb.tools serves them
/// in SIGNED. This cbb checks them under its pinned release roots and
/// writes the Next's files, `CBBL <name> <size> <crc32> <sha256>` CR each,
/// which the Next takes in place of the site's list. The release must not
/// be older than this cbb.
fn check_list(args: &[String], out: &mut dyn Write) -> Result<()> {
    use cbb_core::release;
    let [path] = args else { return Err(Error::msg(USAGE)) };
    let data = read_list(path)?;
    let roots = crate::update::release_roots();
    let installed =
        if release::parse_version(crate::service::VERSION).is_some() { crate::service::VERSION } else { "" };
    check_signed(&data, &roots, crate::uptime::wall_ms(), installed, out)
}

/// check_list's read of its file, up to MAX_CHECK_LIST.
fn read_list(path: &str) -> Result<Vec<u8>> {
    let mut data = Vec::new();
    std::fs::File::open(path)
        .and_then(|f| f.take(MAX_CHECK_LIST + 1).read_to_end(&mut data))
        .context(cbb_core::en!("cannot read {}", path))?;
    if data.len() as u64 > MAX_CHECK_LIST {
        return Err(Error::msg(cbb_core::en!("the signed list is too large")));
    }
    Ok(data)
}

/// check_list's check of the file's data under roots at now_ms.
fn check_signed(
    data: &[u8],
    roots: &[cbb_core::release::Key],
    now_ms: i64,
    installed: &str,
    out: &mut dyn Write,
) -> Result<()> {
    use cbb_core::release::{self, File};
    let text = std::str::from_utf8(data).map_err(|_| Error::msg(cbb_core::en!("the signed list is not text")))?;
    // Only the space every reader passes over: space, tab, CR and LF.
    let mut lines = text.lines().map(|l| l.trim_matches([' ', '\t', '\r', '\n'])).filter(|l| !l.is_empty());
    let (Some(keys), Some(list), None) = (lines.next(), lines.next(), lines.next()) else {
        return Err(Error::msg(cbb_core::en!("the signed list is not keys.json and zxnext.json")));
    };
    let file = |s: &str, what: &str| -> Result<File> {
        serde_json::from_str(s).map_err(|e| Error::with(cbb_core::en!("{} is not a signed file", what), e))
    };
    let (keys, list) = (file(keys, "keys.json")?, file(list, "zxnext.json")?);
    if roots.is_empty() {
        return Err(Error::msg(cbb_core::en!("this cbb pins no release keys, so it cannot check the list")));
    }
    let z = release::check_zxnext(&keys, &list, roots, now_ms, installed).map_err(|e| Error::msg(e.message()))?;
    for f in &z.files {
        write!(out, "CBBL {} {} {} {}\r", f.name, f.size, f.crc32, f.sha256)
            .context(cbb_core::en!("cannot write the list"))?;
    }
    Ok(())
}

/// An error message on one line of printable ASCII, so the Next can show it.
fn status_text(s: &str) -> String {
    let t = to_spectrum(&s.replace('\n', "; "));
    t.iter().map(|&b| if b == 0x60 || b == 0x7F { '?' } else { b as char }).collect()
}

/// Writes the latest text: `CBB1 <len> <crc32>` CR, len bytes, CR.
fn paste(g: &Global, args: &[String]) -> Result<()> {
    let max = match args {
        [] => usize::MAX,
        [f, n] if crate::flag(f) == Some("max") => n.parse().context(cbb_core::en!("the -max value is a number"))?,
        _ => return Err(Error::msg(USAGE)),
    };
    let m =
        request(g, &control::Message::new(control::Header { op: "paste".into(), ..Default::default() }, Vec::new()))?;
    let text = to_spectrum(&String::from_utf8_lossy(&m.payload));
    let text = &text[..text.len().min(max)];
    let mut out = std::io::stdout();
    out.write_all(&frame(text)).context(cbb_core::en!("cannot write the text"))?;
    Ok(())
}

/// Writes the latest image for Layer 2 (crate::nextimage): `CBBI <mode>
/// <len> <crc32>` CR, with mode L (320×256, 256 colours) or H (640×256,
/// 16); once the Next sends a byte, len bytes, the pixels and the
/// palette, then CR.
fn image(g: &Global, args: &[String]) -> Result<()> {
    use crate::nextimage::{self, Mode};
    let (mut mode, mut tape, mut i) = (None, false, 0);
    while i < args.len() {
        match crate::flag(&args[i]) {
            Some("tape") => tape = true,
            Some("mode") => {
                mode = match args.get(i + 1).map(String::as_str) {
                    Some("auto") => None,
                    Some("lo") => Some(Mode::Lo),
                    Some("hi") => Some(Mode::Hi),
                    _ => return Err(Error::msg(USAGE)),
                };
                i += 1;
            }
            _ => return Err(Error::msg(USAGE)),
        }
        i += 1;
    }
    let (kind, data) = latest_image(g)?;
    let img = nextimage::decode(&kind, &data)?;
    let f = nextimage::convert(&img, mode);
    let bytes = f.bytes();
    // Raw both ways: the pixels as they are, and the Next's go unechoed.
    let _raw = RawTerminal::new(READ_TIMEOUT_DECISECONDS, true);
    let mut out = std::io::stdout();
    out.write_all(format!("CBBI {} {} {:08x}\r", f.mode.letter(), bytes.len(), crc32(&bytes)).as_bytes())
        .and_then(|_| out.flush())
        .context(cbb_core::en!("cannot answer the Next"))?;
    // The Next makes room for the image first: then it sends a byte.
    let mut go = [0u8];
    loop {
        match std::io::stdin().read(&mut go) {
            Ok(0) => return Err(Error::msg(cbb_core::en!("the Next did not ask for the image"))),
            Ok(_) => break,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(e) => return Err(Error::with(cbb_core::en!("cannot read from the Next"), e)),
        }
    }
    if tape {
        play_tape(&bytes)?;
        out.write_all(b"\r").and_then(|_| out.flush()).context(cbb_core::en!("cannot answer the Next"))?;
        return Ok(());
    }
    out.write_all(&bytes)
        .and_then(|_| out.write_all(b"\r"))
        .and_then(|_| out.flush())
        .context(cbb_core::en!("cannot write the image"))?;
    Ok(())
}

/// The ROM's tape timings, in T-states at 3.5 MHz: the pilot's halves and
/// how many in a data block, the sync's two, and a bit's two halves.
const TAPE_PILOT: u32 = 2168;
const TAPE_PILOT_HALVES: usize = 3223;
const TAPE_SYNC: [u32; 2] = [667, 735];
const TAPE_ZERO: u32 = 855;
const TAPE_ONE: u32 = 1710;
/// The sound's rate, and the silence between blocks, in samples.
const TAPE_RATE: u64 = 44_100;
const TAPE_GAP: usize = 22_050;

/// The halves of a tape block as the ROM saves one: the pilot, the sync,
/// the flag byte, the data and the XOR of all, each bit two halves, high
/// bit first.
pub fn tape_block(flag: u8, data: &[u8]) -> Vec<u32> {
    let mut h = vec![TAPE_PILOT; TAPE_PILOT_HALVES];
    h.extend(TAPE_SYNC);
    let sum = data.iter().fold(flag, |s, &b| s ^ b);
    for b in std::iter::once(flag).chain(data.iter().copied()).chain(std::iter::once(sum)) {
        for bit in (0..8).rev() {
            let t = if b >> bit & 1 == 1 { TAPE_ONE } else { TAPE_ZERO };
            h.extend([t, t]);
        }
    }
    h
}

/// The sound of halves, a square wave in 16-bit stereo samples; level and
/// what is left of a sample (T-states times the rate) carry on.
struct TapeSound {
    high: bool,
    t: u64,
}

impl TapeSound {
    fn add(&mut self, halves: &[u32], out: &mut Vec<u8>) {
        for &h in halves {
            // T-states times the rate: samples until this half ends.
            self.t += h as u64 * TAPE_RATE;
            let n = self.t / 3_500_000;
            self.t -= n * 3_500_000;
            let v: i16 = if self.high { 20_000 } else { -20_000 };
            for _ in 0..n {
                out.extend(v.to_le_bytes());
                out.extend(v.to_le_bytes());
            }
            self.high = !self.high;
        }
    }
}

/// `.cbb show -tape`: the image as a tape in eleven blocks, each of the
/// Next's 8K banks with its index as the flag and the palette last,
/// played through the Pi's sound, which the Next hands to EAR (NextReg
/// 0xA2 bit 0); a byte 3 from the Next stops it, also when the sound takes
/// nothing more. About 8 minutes.
fn play_tape(bytes: &[u8]) -> Result<()> {
    use std::sync::{Arc, atomic::AtomicBool, atomic::Ordering, mpsc};
    enum Said {
        Stop,
        Written(Result<()>),
    }
    let mut player = std::process::Command::new("aplay")
        .args(["-q", "-t", "raw", "-f", "S16_LE", "-c", "2", "-r", "44100", "-"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .context(cbb_core::en!("the Pi cannot play sound (aplay)"))?;
    let mut pipe = player.stdin.take().ok_or_else(|| Error::msg(cbb_core::en!("the Pi cannot play sound")))?;
    let (tell, said) = mpsc::channel();
    let next = tell.clone();
    std::thread::spawn(move || {
        let mut b = [0u8];
        while let Ok(1) = std::io::stdin().read(&mut b) {
            if b[0] == 3 {
                let _ = next.send(Said::Stop);
                return;
            }
        }
    });
    let stop = Arc::new(AtomicBool::new(false));
    let (sound, stopped, writer) = (bytes.to_vec(), stop.clone(), tell.clone());
    std::thread::spawn(move || {
        let res = write_tape(&sound, &mut pipe, &stopped);
        drop(pipe);
        let _ = writer.send(Said::Written(res));
    });
    let mut written = None;
    loop {
        match said.recv_timeout(std::time::Duration::from_millis(50)) {
            Ok(Said::Stop) => {
                stop.store(true, Ordering::SeqCst);
                let _ = player.kill();
                let _ = player.wait();
                return Ok(());
            }
            Ok(Said::Written(res)) => written = Some(res),
            Err(_) => {}
        }
        // What was written still plays for a moment.
        if written.is_some() && !matches!(player.try_wait(), Ok(None)) {
            return written.unwrap_or(Ok(()));
        }
    }
}

/// Writes the sound of the tape of bytes into out, as play_tape plays it,
/// until stop is set.
fn write_tape(bytes: &[u8], out: &mut impl Write, stop: &std::sync::atomic::AtomicBool) -> Result<()> {
    let mut sound = TapeSound { high: false, t: 0 };
    // Half a second first, for the Next to start listening.
    let mut buf = vec![0u8; TAPE_GAP * 4];
    for (i, block) in bytes.chunks(8192).enumerate() {
        let halves = tape_block(i as u8, block);
        for part in halves.chunks(4096) {
            if stop.load(std::sync::atomic::Ordering::SeqCst) {
                return Ok(());
            }
            sound.add(part, &mut buf);
            out.write_all(&buf).context(cbb_core::en!("the Pi's sound stopped"))?;
            buf.clear();
        }
        let v: i16 = if sound.high { 20_000 } else { -20_000 };
        for _ in 0..TAPE_GAP {
            buf.extend(v.to_le_bytes());
            buf.extend(v.to_le_bytes());
        }
    }
    out.write_all(&buf).context(cbb_core::en!("the Pi's sound stopped"))?;
    Ok(())
}

/// The speeds `cbb next speed` takes, as termios names them: the Pi's
/// Linux has them all, other systems (where the crate builds for the
/// phones) only the common two; none without termios.
#[cfg(any(target_os = "linux", target_os = "android"))]
const SPEEDS: [(u32, libc::speed_t); 9] = [
    (115_200, libc::B115200),
    (230_400, libc::B230400),
    (460_800, libc::B460800),
    (576_000, libc::B576000),
    (921_600, libc::B921600),
    (1_000_000, libc::B1000000),
    (1_152_000, libc::B1152000),
    (1_500_000, libc::B1500000),
    (2_000_000, libc::B2000000),
];
#[cfg(all(unix, not(any(target_os = "linux", target_os = "android"))))]
const SPEEDS: [(u32, libc::speed_t); 2] = [(115_200, libc::B115200), (230_400, libc::B230400)];

#[cfg(unix)]
/// `.cbb speed`'s test of the line (apps/zxnext): `CBBS <baud> <bytes>
/// <crc32>` CR at the line's own speed, then, after half a second, bytes
/// of a fixed pseudo-random sequence at baud, then half a second later
/// the line's own speed again and the status line.
fn speed(args: &[String]) -> Result<()> {
    let (baud, b, n) = speed_args(args)?;
    let data = speed_bytes(n);
    let mut out = std::io::stdout();
    let _raw = RawTerminal::new(1, true);
    out.write_all(format!("CBBS {baud} {n} {:08x}\r", crc32(&data)).as_bytes())
        .and_then(|_| out.flush())
        .context(cbb_core::en!("cannot answer the Next"))?;
    let _speed = LineSpeed::set(b)?;
    std::thread::sleep(std::time::Duration::from_millis(500));
    out.write_all(&data).and_then(|_| out.flush()).context(cbb_core::en!("cannot send to the Next"))?;
    // SAFETY: tcdrain only waits for the output of fd 1.
    unsafe {
        libc::tcdrain(1);
    }
    std::thread::sleep(std::time::Duration::from_millis(500));
    Ok(())
}

#[cfg(unix)]
/// `.cbb speed`'s test of the other way: the line goes to baud, and half a
/// second later `CBBGO` at it; then up to bytes from the Next, until a
/// second passes without one; then the line's own speed again, half a
/// second, and `CBBR <bytes got> <crc32>` before the status line.
fn speed_in(args: &[String]) -> Result<()> {
    let (_, b, n) = speed_args(args)?;
    let mut data = vec![0u8; n];
    let mut got = 0;
    {
        let _raw = RawTerminal::new(10, true);
        let _speed = LineSpeed::set(b)?;
        std::thread::sleep(std::time::Duration::from_millis(500));
        let mut out = std::io::stdout();
        out.write_all(b"\r\nCBBGO\r\n").and_then(|_| out.flush()).context(cbb_core::en!("cannot answer the Next"))?;
        let mut stdin = std::io::stdin();
        while got < n {
            match stdin.read(&mut data[got..]) {
                Ok(0) => break,
                Ok(k) => got += k,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                Err(e) => return Err(Error::with(cbb_core::en!("cannot read from the Next"), e)),
            }
        }
    }
    std::thread::sleep(std::time::Duration::from_millis(500));
    let mut out = std::io::stdout();
    out.write_all(format!("CBBR {got} {:08x}\r", crc32(&data[..got])).as_bytes())
        .and_then(|_| out.flush())
        .context(cbb_core::en!("cannot answer the Next"))
}

#[cfg(unix)]
/// The speed, as a number and as termios names it, and the length of a
/// speed test.
fn speed_args(args: &[String]) -> Result<(u32, libc::speed_t, usize)> {
    let [baud, n] = args else { return Err(Error::msg(USAGE)) };
    let baud: u32 = baud.parse().context(cbb_core::en!("the speed is a number"))?;
    let n: usize = n.parse().context(cbb_core::en!("the length is a number"))?;
    let &(_, b) = SPEEDS
        .iter()
        .find(|s| s.0 == baud)
        .ok_or_else(|| Error::msg(cbb_core::en!("the Pi's line takes no such speed")))?;
    if n > 1 << 20 {
        return Err(Error::msg(cbb_core::en!("at most 1 MiB")));
    }
    Ok((baud, b, n))
}

#[cfg(unix)]
/// The bytes of the speed test: xorshift32 from 1, the low byte of each.
pub fn speed_bytes(n: usize) -> Vec<u8> {
    let mut x: u32 = 1;
    (0..n)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            x as u8
        })
        .collect()
}

#[cfg(unix)]
/// The terminal's speed for a while, then its own again.
struct LineSpeed(Option<libc::termios>);

#[cfg(unix)]
impl LineSpeed {
    fn set(b: libc::speed_t) -> Result<LineSpeed> {
        // SAFETY: tcgetattr, cfset*speed and tcsetattr only read and write
        // the termios struct passed to them.
        unsafe {
            let mut old: libc::termios = std::mem::zeroed();
            if libc::isatty(1) != 1 || libc::tcgetattr(1, &mut old) != 0 {
                return Ok(LineSpeed(None));
            }
            let mut t = old;
            libc::cfsetispeed(&mut t, b);
            libc::cfsetospeed(&mut t, b);
            if libc::tcsetattr(1, libc::TCSADRAIN, &t) != 0 {
                return Err(Error::msg(cbb_core::en!("the Pi's line takes no such speed")));
            }
            Ok(LineSpeed(Some(old)))
        }
    }
}

#[cfg(unix)]
impl Drop for LineSpeed {
    fn drop(&mut self) {
        if let Some(old) = &self.0 {
            // SAFETY: as in set.
            unsafe {
                libc::tcsetattr(1, libc::TCSADRAIN, old);
            }
        }
    }
}

/// The type and bytes of the first PNG or JPEG of the latest copy of
/// images or files, which the service gives with paste-media.
pub(crate) fn latest_image(g: &Global) -> Result<(String, Vec<u8>)> {
    let conn = crate::connect(g)?;
    let mut w = conn.try_clone().context(cbb_core::en!("cannot reach the service"))?;
    control::write(
        &mut w,
        &control::Message::new(control::Header { op: "paste_media".into(), ..Default::default() }, Vec::new()),
    )?;
    let mut r = control::Reader::new(conn);
    let mut next = || -> Result<control::Message> {
        let m = r.read()?.ok_or_else(|| Error::msg(cbb_core::en!("the service closed the connection")))?;
        crate::check(m)
    };
    next()?;
    let mut found: Option<(String, Vec<u8>)> = None;
    loop {
        let m = next()?;
        if m.header.done {
            break;
        }
        let p = m.header.part.ok_or_else(|| Error::msg(cbb_core::en!("the copy's parts did not come as said")))?;
        let take = found.is_none() && (p.kind == "image/png" || p.kind == "image/jpeg");
        if take && p.size as usize > crate::nextimage::MAX_FILE {
            return Err(Error::msg(cbb_core::en!("the image is larger than 48 MiB")));
        }
        let mut data = Vec::new();
        let mut left = if p.dir { 0 } else { p.size.max(0) };
        while left > 0 {
            let d = next()?;
            let n = d.payload.len() as i64;
            if n == 0 || n > left {
                return Err(Error::msg(cbb_core::en!("the copy's parts did not come as said")));
            }
            if take {
                data.extend_from_slice(&d.payload);
            }
            left -= n;
        }
        if take {
            found = Some((p.kind, data));
        }
    }
    found.ok_or_else(|| Error::msg(cbb_core::en!("the latest copy has no PNG or JPEG image")))
}

/// The frame of a text for the Next.
fn frame(text: &[u8]) -> Vec<u8> {
    let mut f = format!("CBB1 {} {:08x}\r", text.len(), crc32(text)).into_bytes();
    f.extend_from_slice(text);
    f.push(b'\r');
    f
}

/// Reads len bytes in the Spectrum character set from standard input, checks
/// their CRC-32 and sends the text to the group, as a hidden one with -hidden.
fn copy(g: &Global, args: &[String]) -> Result<()> {
    let (hidden, args) = match args {
        [f, rest @ ..] if crate::flag(f) == Some("hidden") => (true, rest),
        _ => (false, args),
    };
    let [len, crc] = args else { return Err(Error::msg(USAGE)) };
    let len: usize = len.parse().context(cbb_core::en!("the length is a number"))?;
    let crc = u32::from_str_radix(crc, 16).context(cbb_core::en!("the CRC-32 is 8 hex digits"))?;
    if len > clip::MAX_TEXT {
        return Err(Error::msg(cbb_core::en!("the text is too long")));
    }
    // Fail before the Next sends the text, not after.
    request(g, &control::Message::new(control::Header { op: "status".into(), ..Default::default() }, Vec::new()))?;
    let data = {
        let _raw = RawTerminal::new(READ_TIMEOUT_DECISECONDS, false);
        let mut out = std::io::stdout();
        out.write_all(b"CBBGO\r").and_then(|_| out.flush()).context(cbb_core::en!("cannot answer the Next"))?;
        let mut data = vec![0; len];
        let mut got = 0;
        let mut stdin = std::io::stdin();
        while got < len {
            match stdin.read(&mut data[got..]) {
                Ok(0) => return Err(Error::msg(cbb_core::en!("the Next sent {} of {} bytes and stopped", got, len))),
                Ok(n) => got += n,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                Err(e) => return Err(Error::with(cbb_core::en!("cannot read the text from the Next"), e)),
            }
        }
        data
    };
    if crc32(&data) != crc {
        return Err(Error::msg(cbb_core::en!("the text arrived damaged (CRC-32 mismatch); send it again")));
    }
    let h = control::Header {
        op: "copy".into(),
        kind: if hidden { "secret".into() } else { String::new() },
        ..Default::default()
    };
    request(g, &control::Message::new(h, from_spectrum(&data).into_bytes()))?;
    Ok(())
}

/// UTF-8 to the Spectrum character set: printable ASCII, CR line ends, £ at
/// 0x60 and © at 0x7F, and `?` for every other character (the backtick
/// included, since 0x60 is the pound sign). Cyrillic comes later.
pub fn to_spectrum(s: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\r' => {}
            '\n' => out.push(0x0D),
            '\t' => out.push(b' '),
            '£' => out.push(0x60),
            '©' => out.push(0x7F),
            ' '..='~' if c != '`' => out.push(c as u8),
            _ => out.push(b'?'),
        }
    }
    out
}

/// The Spectrum character set to UTF-8: CR (or CR LF) is a new line, 0x60
/// the pound sign, 0x7F the copyright sign; block graphics, UDGs and BASIC
/// tokens have no text and become `?`.
pub fn from_spectrum(b: &[u8]) -> String {
    let mut out = String::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            0x0D => {
                out.push('\n');
                if b.get(i + 1) == Some(&0x0A) {
                    i += 1;
                }
            }
            0x0A => out.push('\n'),
            0x60 => out.push('£'),
            0x7F => out.push('©'),
            c @ 0x20..=0x7E => out.push(c as char),
            _ => out.push('?'),
        }
        i += 1;
    }
    out
}

/// CRC-32 (IEEE 802.3, as zlib and PiTools' .crc32 compute it).
pub fn crc32(data: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
        }
    }
    !crc
}

/// Puts standard input, when it is a terminal (the UART), into raw mode for
/// as long as it lives: no echo, no line editing, no CR to LF, and a read
/// that gives up after the timeout without a byte. It restores the old mode when
/// dropped.
#[cfg(unix)]
pub(crate) struct RawTerminal(Option<libc::termios>);

/// No terminal to set on a system without termios: the Next's UART is on a
/// Pi.
#[cfg(not(unix))]
pub(crate) struct RawTerminal;

#[cfg(not(unix))]
impl RawTerminal {
    pub(crate) fn new(_timeout: u8, _binary: bool) -> RawTerminal {
        RawTerminal
    }
}

#[cfg(unix)]
impl RawTerminal {
    /// timeout in tenths of a second; binary also turns off the output's
    /// processing (LF to CR LF), for frames.
    pub(crate) fn new(timeout: u8, binary: bool) -> RawTerminal {
        // SAFETY: tcgetattr and tcsetattr only read and write the termios
        // struct passed to them.
        unsafe {
            let mut old: libc::termios = std::mem::zeroed();
            if libc::isatty(0) != 1 || libc::tcgetattr(0, &mut old) != 0 {
                return RawTerminal(None);
            }
            let mut raw = old;
            raw.c_iflag &=
                !(libc::IGNBRK | libc::BRKINT | libc::ICRNL | libc::INLCR | libc::IGNCR | libc::ISTRIP | libc::IXON);
            raw.c_lflag &= !(libc::ECHO | libc::ECHONL | libc::ICANON | libc::ISIG | libc::IEXTEN);
            raw.c_cc[libc::VMIN] = 0;
            raw.c_cc[libc::VTIME] = timeout;
            if binary {
                raw.c_oflag &= !libc::OPOST;
            }
            if libc::tcsetattr(0, libc::TCSANOW, &raw) != 0 {
                return RawTerminal(None);
            }
            if binary {
                // A stray XOFF that came while IXON was on stopped the
                // output, and turning IXON off does not start it again.
                libc::tcflow(0, libc::TCOON);
            }
            RawTerminal(Some(old))
        }
    }
}

#[cfg(unix)]
impl Drop for RawTerminal {
    fn drop(&mut self) {
        if let Some(old) = &self.0 {
            // SAFETY: as in new.
            unsafe {
                libc::tcsetattr(0, libc::TCSANOW, old);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tape block: 3223 pilot halves, the sync, then flag, data and XOR,
    /// two equal halves a bit; its sound keeps to 44.1 kHz without drift.
    #[test]
    fn tape_blocks_as_the_rom_saves_them() {
        let h = tape_block(7, &[0x80, 0x01]);
        assert_eq!(h.len(), 3223 + 2 + 4 * 16);
        assert!(h[..3223].iter().all(|&t| t == 2168));
        assert_eq!(&h[3223..3225], &[667, 735]);
        let bits: Vec<u8> = h[3225..]
            .chunks(2)
            .map(|p| {
                assert_eq!(p[0], p[1]);
                (p[0] == 1710) as u8
            })
            .collect();
        let bytes: Vec<u8> = bits.chunks(8).map(|b| b.iter().fold(0, |a, &x| a << 1 | x)).collect();
        assert_eq!(bytes, [7, 0x80, 0x01, 7 ^ 0x80 ^ 0x01]);
        let mut out = Vec::new();
        let mut s = TapeSound { high: false, t: 0 };
        s.add(&vec![3500; 1000], &mut out); // a second in all
        assert!((44_099..=44_100).contains(&(out.len() / 4)), "{}", out.len() / 4);
    }

    /// The tape's sound: half a second of silence, then each 8K bank as a
    /// block, half a second of its last level after each; stereo samples
    /// at one of two levels. A stop before it starts plays nothing, and a
    /// player that went away stops it with why.
    #[test]
    fn the_tape_plays_each_bank_as_a_block() {
        use std::sync::atomic::AtomicBool;
        let image = vec![0x55u8; 8192 + 10];
        let mut out = Vec::new();
        write_tape(&image, &mut out, &AtomicBool::new(false)).unwrap();
        assert_eq!(out.len() % 4, 0);
        let samples: Vec<i16> = out.chunks(2).map(|b| i16::from_le_bytes([b[0], b[1]])).collect();
        assert!(samples[..TAPE_GAP * 2].iter().all(|&v| v == 0), "no silence first");
        assert!(samples[TAPE_GAP * 2..].iter().all(|&v| v == 20_000 || v == -20_000));
        assert!(samples.chunks(2).all(|c| c[0] == c[1]), "not the same on both channels");
        let halves: u64 = [tape_block(0, &image[..8192]), tape_block(1, &image[8192..])]
            .iter()
            .flatten()
            .map(|&h| u64::from(h))
            .sum();
        let want = (halves * TAPE_RATE / 3_500_000) as usize + 3 * TAPE_GAP;
        assert!(out.len() / 4 >= want - 2 && out.len() / 4 <= want + 2, "{} frames, want {want}", out.len() / 4);

        let mut none = Vec::new();
        write_tape(&image, &mut none, &AtomicBool::new(true)).unwrap();
        assert!(none.is_empty());

        struct Gone;
        impl Write for Gone {
            fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
                Err(std::io::ErrorKind::BrokenPipe.into())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let err = write_tape(&image, &mut Gone, &AtomicBool::new(false)).unwrap_err();
        assert!(err.to_string().contains("sound stopped"), "{err}");
    }

    #[test]
    #[cfg(unix)]
    fn speed_bytes_are_fixed() {
        // xorshift32 from 1: every byte value turns up, as a test of a
        // line should.
        assert_eq!(speed_bytes(4), [0x21, 0x01, 0xC5, 0x4F]);
        let b = speed_bytes(81920);
        assert!((0..=255u8).all(|v| b.contains(&v)));
    }

    #[test]
    fn crc32_check_value() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(crc32(b""), 0);
    }

    #[test]
    fn charset_round_trip() {
        let s = "Hello, World! £5 © 2026\nline two";
        let b = to_spectrum(s);
        assert_eq!(b[0..5], *b"Hello");
        assert!(b.contains(&0x60) && b.contains(&0x7F) && b.contains(&0x0D));
        assert_eq!(from_spectrum(&b), s);
    }

    #[test]
    fn charset_replaces_what_the_spectrum_lacks() {
        assert_eq!(to_spectrum("a`b\r\nαβγδεζ\tz"), b"a?b\r?????? z".to_vec());
        assert_eq!(from_spectrum(&[b'a', 0x0D, 0x0A, 0x90, 0xF5, b'b', 0x0A]), "a\n??b\n");
    }

    #[test]
    fn frame_has_length_and_crc() {
        assert_eq!(frame(b"123456789"), b"CBB1 9 cbf43926\r123456789\r".to_vec());
        assert_eq!(frame(b""), b"CBB1 0 00000000\r\r".to_vec());
    }

    /// check-list takes the lists the Go vectors take and writes their
    /// files for the Next; it refuses the others and writes nothing.
    #[test]
    fn check_list_vectors() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../testdata/interop/go-zxnext.json");
        let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let roots: Vec<cbb_core::release::Key> = serde_json::from_value(v["roots"].clone()).unwrap();
        for c in v["vectors"].as_array().unwrap() {
            let data = format!("{}\n{}\n", c["keys"], c["list"]);
            let mut out = Vec::new();
            let got = check_signed(
                data.as_bytes(),
                &roots,
                c["now_ms"].as_i64().unwrap(),
                c["installed"].as_str().unwrap(),
                &mut out,
            );
            let name = c["name"].as_str().unwrap();
            assert_eq!(got.is_ok(), c["ok"].as_bool().unwrap(), "{name}: {got:?}");
            let out = String::from_utf8(out).unwrap();
            if got.is_ok() {
                assert_eq!(out.matches("CBBL ").count(), 4, "{name}: {out}");
                assert!(out.contains(&format!("CBBL cbb 4000 0a0a0a0a {}\r", "d".repeat(64))), "{name}: {out}");
            } else {
                assert!(out.is_empty(), "{name}: {out}");
            }
        }
        // The list as cbb.tools serves it, read from a file: each file
        // carries both signatures, larger than a file of one.
        let c = &v["vectors"][0];
        let path = std::env::temp_dir().join(format!("cbb-next-list-{}", std::process::id()));
        std::fs::write(&path, format!("{}\n{}\n", c["keys"], c["list"])).unwrap();
        let data = read_list(path.to_str().unwrap()).unwrap();
        assert!(data.len() > 16 << 10, "{}", data.len());
        let mut out = Vec::new();
        check_signed(&data, &roots, c["now_ms"].as_i64().unwrap(), c["installed"].as_str().unwrap(), &mut out).unwrap();
        // Space, tab, CR and LF around a line are passed over, as every
        // reader does; other white space is not.
        let (now, installed) = (c["now_ms"].as_i64().unwrap(), c["installed"].as_str().unwrap());
        let around = format!(" \t{}\t \r\n\n{} \r\n", c["keys"], c["list"]);
        assert!(check_signed(around.as_bytes(), &roots, now, installed, &mut Vec::new()).is_ok());
        for space in ["\u{a0}", "\u{3000}", "\u{b}", "\u{85}"] {
            for data in
                [format!("{space}{}\n{}\n", c["keys"], c["list"]), format!("{}\n{}{space}\n", c["keys"], c["list"])]
            {
                assert!(check_signed(data.as_bytes(), &roots, now, installed, &mut Vec::new()).is_err(), "{space:?}");
            }
        }
        std::fs::write(&path, vec![b' '; MAX_CHECK_LIST as usize + 1]).unwrap();
        assert!(read_list(path.to_str().unwrap()).is_err());
        std::fs::remove_file(&path).unwrap();
        let mut out = Vec::new();
        assert!(check_signed(b"{}\n", &roots, 0, "", &mut out).is_err());
        assert!(check_signed(b"{}\n{}\n{}\n", &roots, 0, "", &mut out).is_err());
    }

    #[test]
    fn status_text_is_one_ascii_line() {
        assert_eq!(status_text("bad\nthing «x»"), "bad; thing ?x?");
        assert_eq!(status_text("£1 ©"), "?1 ?");
    }
}
