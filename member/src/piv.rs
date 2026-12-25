// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Speaking PIV (NIST SP 800-73-4) with a YubiKey: selecting the application,
//! its PIN, and a retired slot's certificate object, for the recovery secret
//! on the card ([`recovery`]). The YubiKey may be in daily use for other
//! things, so nothing else on it is touched. cbb does this itself, without
//! cbb-helper; the card is reached through PC/SC (pcscd's socket on Linux,
//! PCSC.framework on a Mac, winscard on Windows), or through a phone
//! ([`ccid`]).

use crate::error::{Error, Result};

/// A connection to one card: transmit sends an APDU and returns the answer
/// with its status word last. Dropping it disconnects.
pub trait Card: Send {
    fn transmit(&mut self, apdu: &[u8]) -> Result<Vec<u8>>;
}

/// The PIV application's identifier.
const AID: &[u8] = &[0xa0, 0x00, 0x00, 0x03, 0x08];

/// The retired key slots, where the recovery key goes.
pub const FIRST_SLOT: u8 = 0x82;
pub const LAST_SLOT: u8 = 0x95;
/// The PIV application PIN's reference.
const PIN_REF: u8 = 0x80;

/// The most one command takes from the card: a certificate object is at
/// most a few kilobytes.
const MAX_ANSWER: usize = 16 << 10;

pub mod ccid;
pub mod recovery;

pub const NO_CARD: &str = cbb_core::en!("no YubiKey found: plug it in, or hold it to the reader");
pub const TWO_CARDS: &str = cbb_core::en!("two YubiKeys hold the recovery key: leave only one plugged in");
pub const BLOCKED: &str =
    cbb_core::en!("the YubiKey's PIN is blocked: unblock it with its PUK (ykman piv access unblock-pin)");

fn refused(sw: u16) -> Error {
    Error::msg(cbb_core::en!("the YubiKey refused: status {}", format!("{:04x}", sw)))
}

/// The data object of a retired slot's certificate: 5FC10D for slot 82, up
/// to 5FC120 for slot 95.
fn cert_object(slot: u8) -> [u8; 3] {
    [0x5f, 0xc1, 0x0d + slot - FIRST_SLOT]
}

/// Sends one command and returns its data, following the card's "more
/// data" answers (61xx) with GET RESPONSE, and its status word.
fn transmit(c: &mut dyn Card, apdu: &[u8]) -> Result<(Vec<u8>, u16)> {
    let mut out = Vec::new();
    let mut apdu = apdu.to_vec();
    loop {
        let r = c.transmit(&apdu)?;
        if r.len() < 2 {
            return Err(Error::msg(cbb_core::en!("the YubiKey answered without a status word")));
        }
        out.extend_from_slice(&r[..r.len() - 2]);
        if out.len() > MAX_ANSWER {
            return Err(Error::msg(cbb_core::en!("the YubiKey's answer is too long")));
        }
        let (sw1, sw2) = (r[r.len() - 2], r[r.len() - 1]);
        if sw1 != 0x61 {
            return Ok((out, u16::from(sw1) << 8 | u16::from(sw2)));
        }
        apdu = vec![0x00, 0xc0, 0x00, 0x00, sw2];
    }
}

/// Builds a short APDU: CLA INS P1 P2, then Lc and data when there is data,
/// then Le 00; data longer than 255 bytes goes in a chain of commands (CLA
/// 10 on all but the last), and the last one's answer is returned.
fn command(c: &mut dyn Card, ins: u8, p1: u8, p2: u8, mut data: &[u8]) -> Result<(Vec<u8>, u16)> {
    while data.len() > 255 {
        let mut apdu = vec![0x10, ins, p1, p2, 255];
        apdu.extend_from_slice(&data[..255]);
        let (_, sw) = transmit(c, &apdu)?;
        if sw != 0x9000 {
            return Ok((Vec::new(), sw));
        }
        data = &data[255..];
    }
    let mut apdu = vec![0x00, ins, p1, p2];
    if !data.is_empty() {
        apdu.push(data.len() as u8);
        apdu.extend_from_slice(data);
    }
    apdu.push(0);
    transmit(c, &apdu)
}

/// Yubico's factory management key, which every YubiKey leaves the factory
/// with: the bytes 1 to 8, three times. It is public, printed in Yubico's
/// documentation, and no secret; cbb uses it only to find out whether a
/// card still has it (`piv::recovery`). Computed here, once for all of
/// cbb's Rust, rather than written out.
pub fn factory_management_key() -> [u8; 24] {
    core::array::from_fn(|i| (i % 8) as u8 + 1)
}

/// Selects the PIV application.
pub fn select(c: &mut dyn Card) -> Result<()> {
    match command(c, 0xa4, 0x04, 0x00, AID)? {
        (_, 0x9000) => Ok(()),
        (_, sw) => Err(refused(sw)),
    }
}

/// Checks the PIN, which the card then takes as given until the connection
/// ends.
pub fn verify(c: &mut dyn Card, pin: &str) -> Result<()> {
    if !(6..=8).contains(&pin.len()) {
        return Err(Error::msg(cbb_core::en!("a YubiKey's PIN has 6 to 8 characters")));
    }
    let mut p = [0xffu8; 8];
    p[..pin.len()].copy_from_slice(pin.as_bytes());
    match command(c, 0x20, 0x00, PIN_REF, &p)?.1 {
        0x9000 => Ok(()),
        0x6983 => Err(Error::msg(BLOCKED)),
        sw if sw & 0xfff0 == 0x63c0 => match sw & 0xf {
            0 => Err(Error::msg(BLOCKED)),
            left => {
                Err(Error::msg(cbb_core::en!("wrong PIN for the YubiKey; {} attempts left before it is blocked", left)))
            }
        },
        sw => Err(refused(sw)),
    }
}

pub const NO_FREE_SLOT: &str = cbb_core::en!("every retired PIV slot of this YubiKey is in use");

/// Stores cert, DER, as slot's certificate; the management key must be
/// authenticated first (`recovery`).
pub fn put_certificate(c: &mut dyn Card, slot: u8, cert: &[u8]) -> Result<()> {
    if !(FIRST_SLOT..=LAST_SLOT).contains(&slot) {
        return Err(Error::msg(cbb_core::en!("not a retired PIV slot")));
    }
    let obj = tlv(0x53, &[tlv(0x70, cert), tlv(0x71, &[0]), tlv(0xfe, &[])].concat());
    let data = [tlv(0x5c, &cert_object(slot)), obj].concat();
    match command(c, 0xdb, 0x3f, 0xff, &data)?.1 {
        0x9000 => Ok(()),
        sw => Err(refused(sw)),
    }
}

/// Empties the certificate object of slot.
fn drop_certificate(c: &mut dyn Card, slot: u8) -> Result<()> {
    let data = [tlv(0x5c, &cert_object(slot)), tlv(0x53, &[])].concat();
    match command(c, 0xdb, 0x3f, 0xff, &data)?.1 {
        0x9000 => Ok(()),
        sw => Err(refused(sw)),
    }
}

/// Encodes tag, length (BER) and value.
fn tlv(tag: u8, v: &[u8]) -> Vec<u8> {
    let mut out = vec![tag];
    match v.len() {
        n if n < 0x80 => out.push(n as u8),
        n if n < 0x100 => out.extend_from_slice(&[0x81, n as u8]),
        n => out.extend_from_slice(&[0x82, (n >> 8) as u8, n as u8]),
    }
    out.extend_from_slice(v);
    out
}

/// Reads one TLV with tag at the start of b: its value and what follows.
fn read_tlv(b: &[u8], tag: u8) -> Option<(&[u8], &[u8])> {
    if b.len() < 2 || b[0] != tag {
        return None;
    }
    let (n, i) = match b[1] {
        0x81 => (usize::from(*b.get(2)?), 3),
        0x82 => (usize::from(*b.get(2)?) << 8 | usize::from(*b.get(3)?), 4),
        l if l >= 0x80 => return None,
        l => (usize::from(l), 2),
    };
    if b.len() - i.min(b.len()) < n || b.len() < i {
        return None;
    }
    Some((&b[i..i + n], &b[i + n..]))
}

/// The one card of cards that answers SELECT PIV, for a step on a card that
/// need not hold a key of cbb yet (`inspect`, `seal`): none, or two, is
/// refused before anything is asked of either.
pub fn one_piv(cards: Vec<Box<dyn Card>>) -> Result<Box<dyn Card>> {
    let mut found = Vec::new();
    for mut c in cards {
        if select(c.as_mut()).is_ok() {
            found.push(c);
        }
    }
    match found.len() {
        0 => Err(Error::msg(NO_CARD)),
        1 => Ok(found.pop().expect("one card")),
        _ => Err(Error::msg(TWO_CARDS)),
    }
}

/// `one_piv` among the cards PC/SC finds.
pub fn one_piv_card() -> Result<Box<dyn Card>> {
    one_piv(cards()?)
}

/// Every card in the readers PC/SC lists, connected.
fn cards() -> Result<Vec<Box<dyn Card>>> {
    #[cfg(all(unix, not(target_os = "macos")))]
    return crate::third_party::pcsclite::cards();
    #[cfg(target_os = "macos")]
    return mac::cards();
    #[cfg(windows)]
    return win::cards();
    #[allow(unreachable_code)]
    Err(Error::msg(cbb_core::en!("a YubiKey is not read on this system")))
}

/// Joins the reader names of a multi-string, each ended by NUL, the list by
/// another.
#[cfg(any(target_os = "macos", windows, test))]
fn reader_names<T: Copy + PartialEq + Default>(b: &[T]) -> Vec<Vec<T>> {
    b.split(|c| *c == T::default()).take_while(|s| !s.is_empty()).map(<[T]>::to_vec).collect()
}

/// SCARD_IO_REQUEST for T=1, as the platforms lay it out.
#[cfg(any(target_os = "macos", windows))]
#[repr(C)]
struct IoRequest {
    protocol: u32,
    length: u32,
}

#[cfg(any(target_os = "macos", windows))]
const PROTOCOL_T1: u32 = 2;
#[cfg(any(target_os = "macos", windows))]
const SHARE_EXCLUSIVE: u32 = 1;
#[cfg(any(target_os = "macos", windows))]
const SCOPE_SYSTEM: u32 = 2;
#[cfg(any(target_os = "macos", windows))]
const LEAVE_CARD: u32 = 0;
#[cfg(any(target_os = "macos", windows))]
const NO_READERS: u32 = 0x8010_002e;

#[cfg(any(target_os = "macos", windows))]
fn scard_err(what: &str, r: i32) -> Error {
    Error::msg(cbb_core::en!("{}: PC/SC error {}", what, format!("{:#x}", r as u32)))
}

/// A context, released once its last card is dropped.
#[cfg(any(target_os = "macos", windows))]
struct Context<C: Copy>(C, unsafe extern "system" fn(C) -> i32);

#[cfg(any(target_os = "macos", windows))]
impl<C: Copy> Drop for Context<C> {
    fn drop(&mut self) {
        // SAFETY: the context was established and is released once.
        unsafe { (self.1)(self.0) };
    }
}

#[cfg(target_os = "macos")]
mod mac {
    use std::ffi::{CString, c_char};
    use std::sync::Arc;

    use super::*;

    // On a Mac SCARDCONTEXT and SCARDHANDLE are int32_t, DWORD uint32_t.
    #[link(name = "PCSC", kind = "framework")]
    unsafe extern "system" {
        fn SCardEstablishContext(scope: u32, r1: *const u8, r2: *const u8, ctx: *mut i32) -> i32;
        fn SCardReleaseContext(ctx: i32) -> i32;
        fn SCardListReaders(ctx: i32, groups: *const c_char, readers: *mut c_char, n: *mut u32) -> i32;
        fn SCardConnect(
            ctx: i32,
            reader: *const c_char,
            share: u32,
            proto: u32,
            card: *mut i32,
            active: *mut u32,
        ) -> i32;
        fn SCardDisconnect(card: i32, disposition: u32) -> i32;
        fn SCardTransmit(
            card: i32,
            send_pci: *const IoRequest,
            send: *const u8,
            send_len: u32,
            recv_pci: *mut IoRequest,
            recv: *mut u8,
            recv_len: *mut u32,
        ) -> i32;
    }

    struct MacCard {
        card: i32,
        _ctx: Arc<Context<i32>>,
    }

    impl Card for MacCard {
        fn transmit(&mut self, apdu: &[u8]) -> Result<Vec<u8>> {
            let send = IoRequest { protocol: PROTOCOL_T1, length: 8 };
            let mut out = vec![0u8; 258];
            let mut n = out.len() as u32;
            // SAFETY: the buffers are valid for the lengths given.
            let r = unsafe {
                SCardTransmit(
                    self.card,
                    &send,
                    apdu.as_ptr(),
                    apdu.len() as u32,
                    std::ptr::null_mut(),
                    out.as_mut_ptr(),
                    &mut n,
                )
            };
            if r != 0 {
                return Err(scard_err("SCardTransmit", r));
            }
            out.truncate(n as usize);
            Ok(out)
        }
    }

    impl Drop for MacCard {
        fn drop(&mut self) {
            // SAFETY: the card was connected and is disconnected once.
            unsafe { SCardDisconnect(self.card, LEAVE_CARD) };
        }
    }

    pub(super) fn cards() -> Result<Vec<Box<dyn Card>>> {
        let mut ctx = 0i32;
        // SAFETY: ctx receives the context.
        let r = unsafe { SCardEstablishContext(SCOPE_SYSTEM, std::ptr::null(), std::ptr::null(), &mut ctx) };
        if r != 0 {
            return Err(scard_err("SCardEstablishContext", r));
        }
        let ctx = Arc::new(Context(ctx, SCardReleaseContext));
        let mut n = 0u32;
        // SAFETY: a null buffer asks for the length.
        let r = unsafe { SCardListReaders(ctx.0, std::ptr::null(), std::ptr::null_mut(), &mut n) };
        if r as u32 == NO_READERS || (r == 0 && n == 0) {
            return Err(Error::msg(NO_CARD));
        }
        if r != 0 {
            return Err(scard_err("SCardListReaders", r));
        }
        let mut buf = vec![0 as c_char; n as usize];
        // SAFETY: buf has n bytes.
        let r = unsafe { SCardListReaders(ctx.0, std::ptr::null(), buf.as_mut_ptr(), &mut n) };
        if r != 0 {
            return Err(scard_err("SCardListReaders", r));
        }
        buf.truncate(n as usize);
        let mut out: Vec<Box<dyn Card>> = Vec::new();
        for name in reader_names(&buf) {
            let name: Vec<u8> = name.iter().map(|c| *c as u8).collect();
            let Ok(name) = CString::new(name) else { continue };
            let (mut card, mut proto) = (0i32, 0u32);
            // SAFETY: name is NUL-terminated; card and proto receive values.
            let r = unsafe { SCardConnect(ctx.0, name.as_ptr(), SHARE_EXCLUSIVE, PROTOCOL_T1, &mut card, &mut proto) };
            if r == 0 {
                out.push(Box::new(MacCard { card, _ctx: Arc::clone(&ctx) }));
            }
        }
        if out.is_empty() {
            return Err(Error::msg(NO_CARD));
        }
        Ok(out)
    }
}

#[cfg(windows)]
mod win {
    use std::sync::Arc;

    use super::*;

    // SCARDCONTEXT and SCARDHANDLE are ULONG_PTR, DWORD u32, LONG i32.
    #[link(name = "winscard")]
    unsafe extern "system" {
        fn SCardEstablishContext(scope: u32, r1: *const u8, r2: *const u8, ctx: *mut usize) -> i32;
        fn SCardReleaseContext(ctx: usize) -> i32;
        fn SCardListReadersW(ctx: usize, groups: *const u16, readers: *mut u16, n: *mut u32) -> i32;
        fn SCardConnectW(
            ctx: usize,
            reader: *const u16,
            share: u32,
            proto: u32,
            card: *mut usize,
            active: *mut u32,
        ) -> i32;
        fn SCardDisconnect(card: usize, disposition: u32) -> i32;
        fn SCardTransmit(
            card: usize,
            send_pci: *const IoRequest,
            send: *const u8,
            send_len: u32,
            recv_pci: *mut IoRequest,
            recv: *mut u8,
            recv_len: *mut u32,
        ) -> i32;
    }

    struct WinCard {
        card: usize,
        _ctx: Arc<Context<usize>>,
    }

    impl Card for WinCard {
        fn transmit(&mut self, apdu: &[u8]) -> Result<Vec<u8>> {
            let send = IoRequest { protocol: PROTOCOL_T1, length: 8 };
            let mut out = vec![0u8; 258];
            let mut n = out.len() as u32;
            // SAFETY: the buffers are valid for the lengths given.
            let r = unsafe {
                SCardTransmit(
                    self.card,
                    &send,
                    apdu.as_ptr(),
                    apdu.len() as u32,
                    std::ptr::null_mut(),
                    out.as_mut_ptr(),
                    &mut n,
                )
            };
            if r != 0 {
                return Err(scard_err("SCardTransmit", r));
            }
            out.truncate(n as usize);
            Ok(out)
        }
    }

    impl Drop for WinCard {
        fn drop(&mut self) {
            // SAFETY: the card was connected and is disconnected once.
            unsafe { SCardDisconnect(self.card, LEAVE_CARD) };
        }
    }

    pub(super) fn cards() -> Result<Vec<Box<dyn Card>>> {
        let mut ctx = 0usize;
        // SAFETY: ctx receives the context.
        let r = unsafe { SCardEstablishContext(SCOPE_SYSTEM, std::ptr::null(), std::ptr::null(), &mut ctx) };
        if r != 0 {
            return Err(scard_err("SCardEstablishContext", r));
        }
        let ctx = Arc::new(Context(ctx, SCardReleaseContext));
        let mut n = 0u32;
        // SAFETY: a null buffer asks for the length.
        let r = unsafe { SCardListReadersW(ctx.0, std::ptr::null(), std::ptr::null_mut(), &mut n) };
        if r as u32 == NO_READERS || (r == 0 && n == 0) {
            return Err(Error::msg(NO_CARD));
        }
        if r != 0 {
            return Err(scard_err("SCardListReaders", r));
        }
        let mut buf = vec![0u16; n as usize];
        // SAFETY: buf has n characters.
        let r = unsafe { SCardListReadersW(ctx.0, std::ptr::null(), buf.as_mut_ptr(), &mut n) };
        if r != 0 {
            return Err(scard_err("SCardListReaders", r));
        }
        buf.truncate(n as usize);
        let mut out: Vec<Box<dyn Card>> = Vec::new();
        for mut name in reader_names(&buf) {
            name.push(0);
            let (mut card, mut proto) = (0usize, 0u32);
            // SAFETY: name is NUL-terminated; card and proto receive values.
            let r = unsafe { SCardConnectW(ctx.0, name.as_ptr(), SHARE_EXCLUSIVE, PROTOCOL_T1, &mut card, &mut proto) };
            if r == 0 {
                out.push(Box::new(WinCard { card, _ctx: Arc::clone(&ctx) }));
            }
        }
        if out.is_empty() {
            return Err(Error::msg(NO_CARD));
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A card with the PIV application and nothing in it: PIN 123456 with
    /// three tries, and command chaining.
    struct Fake {
        tries: u8,
        selected: bool,
        chain: Vec<u8>,
    }

    impl Fake {
        fn new() -> Fake {
            Fake { tries: 3, selected: false, chain: Vec::new() }
        }
    }

    fn sw(mut data: Vec<u8>, w: u16) -> Vec<u8> {
        data.extend_from_slice(&w.to_be_bytes());
        data
    }

    impl Card for Fake {
        fn transmit(&mut self, apdu: &[u8]) -> Result<Vec<u8>> {
            let data = if apdu.len() > 5 { &apdu[5..5 + usize::from(apdu[4])] } else { &[] };
            if apdu[0] & 0x10 != 0 {
                self.chain.extend(data);
                return Ok(sw(vec![], 0x9000));
            }
            let data = [std::mem::take(&mut self.chain), data.to_vec()].concat();
            Ok(match apdu[1] {
                0xa4 if data == AID => {
                    self.selected = true;
                    sw(vec![], 0x9000)
                }
                0xa4 => sw(vec![], 0x6a82),
                0x20 if self.selected && self.tries == 0 => sw(vec![], 0x6983),
                0x20 if self.selected && data == b"123456\xff\xff" => {
                    self.tries = 3;
                    sw(vec![], 0x9000)
                }
                0x20 if self.selected => {
                    self.tries -= 1;
                    sw(vec![], 0x63c0 | u16::from(self.tries))
                }
                _ => sw(vec![], 0x6d00),
            })
        }
    }

    #[test]
    fn wrong_pin() {
        let mut card = Fake::new();
        select(&mut card).unwrap();
        let e = verify(&mut card, "654321").unwrap_err();
        assert!(e.message().contains("2 attempts left"), "{}", e.message());
        let _ = verify(&mut card, "654321");
        let _ = verify(&mut card, "654321");
        assert_eq!(verify(&mut card, "123456").unwrap_err().message(), BLOCKED);
        assert!(verify(&mut card, "12345").is_err(), "a PIN of 5 characters");
    }

    #[test]
    fn one_piv_takes_the_only_card_with_piv() {
        struct NoPiv;
        impl Card for NoPiv {
            fn transmit(&mut self, _: &[u8]) -> Result<Vec<u8>> {
                Ok(vec![0x6a, 0x82])
            }
        }
        let mut got = one_piv(vec![Box::new(NoPiv), Box::new(Fake::new())]).unwrap();
        select(got.as_mut()).unwrap();
        assert_eq!(one_piv(vec![Box::new(Fake::new()), Box::new(Fake::new())]).err().unwrap().message(), TWO_CARDS);
        assert_eq!(one_piv(vec![Box::new(NoPiv)]).err().unwrap().message(), NO_CARD);
        assert_eq!(one_piv(Vec::new()).err().unwrap().message(), NO_CARD);
    }

    /// Yubico's factory management key: 0102030405060708 three times
    /// (Yubico, "PIV: default values").
    #[test]
    fn factory_management_key_is_yubicos() {
        let hex: String = factory_management_key().iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(hex, "010203040506070801020304050607080102030405060708");
    }

    /// A card that gives the answers it was given, in order, and records
    /// the commands it took.
    struct Script(std::collections::VecDeque<Vec<u8>>, Vec<Vec<u8>>);

    impl Card for Script {
        fn transmit(&mut self, apdu: &[u8]) -> Result<Vec<u8>> {
            self.1.push(apdu.to_vec());
            Ok(self.0.pop_front().unwrap_or_else(|| sw(vec![], 0x6d00)))
        }
    }

    fn script(answers: Vec<Vec<u8>>) -> Script {
        Script(answers.into(), Vec::new())
    }

    /// What a card's answers that are not as PIV says (NIST SP 800-73-4)
    /// give: no status word, more than any answer, a chain the card
    /// refuses midway, and a status word each command does not expect,
    /// which names its four hex digits.
    #[test]
    fn answers_that_are_not_as_piv_says_are_refused() {
        let err = |r: Result<()>| r.unwrap_err().to_string();
        let mut c = script(vec![vec![0x90]]);
        assert!(err(select(&mut c)).contains("without a status word"));
        let big = sw(vec![0; 250], 0x61ff);
        let mut c = script(vec![big; MAX_ANSWER / 250 + 2]);
        assert!(err(select(&mut c)).contains("too long"));
        let mut c = script(vec![sw(vec![], 0x6a80)]);
        assert_eq!(command(&mut c, 0xdb, 0x3f, 0xff, &[0; 300]).unwrap(), (Vec::new(), 0x6a80), "the chain stops");
        assert_eq!(c.1.len(), 1, "no command after the refused part");

        assert!(err(verify(&mut script(vec![sw(vec![], 0x6a80)]), "123456")).contains("status 6a80"));
        assert!(err(verify(&mut script(vec![sw(vec![], 0x63c0)]), "123456")).contains("blocked"));
        assert!(err(verify(&mut script(vec![]), "123")).contains("6 to 8"));
    }

    /// A certificate goes only in a retired slot.
    #[test]
    fn a_certificate_goes_only_in_a_retired_slot() {
        assert!(put_certificate(&mut script(vec![]), 0x9a, &[1]).unwrap_err().to_string().contains("not a retired"));
    }

    #[test]
    fn chains_long_commands() {
        let mut card = Fake::new();
        select(&mut card).unwrap();
        // The AID with 300 bytes after it is not the PIV application's.
        let (_, sw) = command(&mut card, 0xa4, 0x04, 0x00, &[0u8; 300]).unwrap();
        assert_eq!(sw, 0x6a82);
    }

    #[test]
    fn reads_tlvs() {
        for n in [0usize, 0x7f, 0x80, 0xff, 0x100, 0x1234] {
            let mut b = tlv(0x53, &vec![0; n]);
            b.push(1);
            let (v, rest) = read_tlv(&b, 0x53).unwrap();
            assert_eq!((v.len(), rest.len()), (n, 1));
        }
        for b in [&[][..], &[0x53], &[0x54, 0], &[0x53, 0x83, 0, 0, 1], &[0x53, 0x81], &[0x53, 0x82, 1], &[0x53, 2, 0]]
        {
            assert!(read_tlv(b, 0x53).is_none(), "{b:02x?}");
        }
    }

    #[test]
    fn splits_reader_names() {
        let names = reader_names(b"Yubico YubiKey\0Other\0\0".as_slice());
        assert_eq!(names, [b"Yubico YubiKey".to_vec(), b"Other".to_vec()]);
        assert!(reader_names(b"\0".as_slice()).is_empty());
    }
}
