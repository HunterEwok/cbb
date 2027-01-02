// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The tokens that are a map: of UnifiedPush, the endpoint a phone's distributor
//! gave, with the phone's keys; which endpoints are posted to; and which addresses are
//! dialed for them. Of Huawei, its token with the phone's language.

use std::net::{IpAddr, Ipv4Addr};

use cbb_core::cbor::{self, Value};

/// The longest endpoint: its token, with the keys, within what an address of the
/// service holds.
const MAX_URL: usize = cbb_core::wake::MAX_TOKEN - 92;

/// A UnifiedPush token: the endpoint and RFC 8291's keys.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct UnifiedPush<'a> {
    pub url: &'a str,
    pub p256dh: &'a [u8; 65],
    pub auth: &'a [u8; 16],
}

impl<'a> UnifiedPush<'a> {
    /// Reads a token; None for one that is not of this form, whose endpoint
    /// is not posted to or whose key is not a point of P-256.
    pub fn read(token: &'a [u8]) -> Option<UnifiedPush<'a>> {
        let v = cbor::decode(token).ok()?;
        if v.as_map()?.len() != 3 {
            return None;
        }
        let url = v.get(1).and_then(Value::as_text).filter(|u| u.len() <= MAX_URL && up_url(u))?;
        let p256dh: &[u8; 65] = v.get(2).and_then(Value::as_bytes)?.try_into().ok()?;
        // RFC 8291's key: an uncompressed point of P-256.
        if p256dh[0] != 4 || p256::PublicKey::from_sec1_bytes(p256dh).is_err() {
            return None;
        }
        let auth = v.get(3).and_then(Value::as_bytes)?.try_into().ok()?;
        Some(UnifiedPush { url, p256dh, auth })
    }
}

/// A token of Huawei's Push Kit, and in which language the phone shows its apps.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Huawei<'a> {
    pub token: &'a str,
    pub language: &'a str,
}

impl<'a> Huawei<'a> {
    /// Reads a token; None for one that is not of this form.
    pub fn read(token: &'a [u8]) -> Option<Huawei<'a>> {
        let v = cbor::decode(token).ok()?;
        if v.as_map()?.len() != 2 {
            return None;
        }
        let text = |k| v.get(k).and_then(Value::as_text).filter(|t| !t.is_empty());
        let token = text(1).filter(|t| t.bytes().all(|b| b.is_ascii_graphic()))?;
        let language = text(2).filter(|l| l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))?;
        Some(Huawei { token, language })
    }
}

/// Whether a UnifiedPush endpoint may be posted to: printable ASCII,
/// `https://`, no user, no fragment, a host name (never an address) of two
/// labels at least, and port 443 when one is named. That the name leads
/// only to public addresses is checked on the address dialed
/// ([`public_ip`]).
fn up_url(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else { return false };
    if !url.bytes().all(|b| (0x21..=0x7e).contains(&b)) || url.contains('#') {
        return false;
    }
    let authority = rest.split(['/', '?']).next().unwrap_or("");
    if authority.contains('@') {
        return false;
    }
    let host = match authority.rsplit_once(':') {
        Some((h, "443")) => h,
        Some(_) => return false,
        None => authority,
    };
    let labels: Vec<&str> = host.split('.').collect();
    let label = |l: &&str| {
        (1..=63).contains(&l.len())
            && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            && !l.starts_with('-')
            && !l.ends_with('-')
    };
    host.len() <= 253
        && labels.len() >= 2
        && labels.iter().all(label)
        // No top-level name starts with a digit; a resolver may read such a
        // last label as part of an address (hex, octal or decimal).
        && labels.last().is_some_and(|l| !l.starts_with(|c: char| c.is_ascii_digit()))
}

/// Whether an IPv4 address is one of the internet: none of this network
/// (0/8), private (10/8, 172.16/12, 192.168/16), shared (100.64/10),
/// loopback (127/8), link-local (169.254/16), IETF protocol assignments
/// (192.0.0/24), benchmarking (198.18/15), multicast (224/4) or reserved
/// (240/4).
fn public_v4(a: Ipv4Addr) -> bool {
    let [x, y, z, _] = a.octets();
    !(x == 0
        || x == 10
        || (x == 192 && y == 0 && z == 0)
        || (x == 198 && (y == 18 || y == 19))
        || x == 127
        || x >= 224
        || (x == 172 && (16..32).contains(&y))
        || (x == 192 && y == 168)
        || (x == 100 && (64..128).contains(&y))
        || (x == 169 && y == 254))
}

/// Whether an address may be dialed for an endpoint: a public IPv4 address ([`public_v4`]), or an IPv6 address that is not loopback,
/// unspecified, multicast, link-local, site-local (fec0::/10),
/// unique-local (fc00::/7), IPv4-compatible (::/96), NAT64 of local use
/// (64:ff9b:1::/48) or Teredo (2001::/32), nor carries a refused IPv4
/// address in a mapped (::ffff:0:0/96), translated (::ffff:0:0:0/96),
/// NAT64 (64:ff9b::/96) or 6to4 (2002::/16) form.
pub(super) fn public_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => public_v4(v4),
        IpAddr::V6(v6) => {
            let o = v6.octets();
            let s = v6.segments();
            let embedded = |b: &[u8]| -> bool { <[u8; 4]>::try_from(b).is_ok_and(|q| public_v4(Ipv4Addr::from(q))) };
            let first = s.first().copied().unwrap_or(0);
            !(v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                || (first & 0xffc0) == 0xfe80
                || (first & 0xffc0) == 0xfec0
                || (first & 0xfe00) == 0xfc00
                || s.get(..6) == Some(&[0, 0, 0, 0, 0, 0][..])
                || s.get(..3) == Some(&[0x64, 0xff9b, 1][..])
                || s.get(..2) == Some(&[0x2001, 0][..])
                || (s.get(..6) == Some(&[0, 0, 0, 0, 0, 0xffff][..]) && !embedded(o.get(12..).unwrap_or_default()))
                || (s.get(..6) == Some(&[0, 0, 0, 0, 0xffff, 0][..]) && !embedded(o.get(12..).unwrap_or_default()))
                || (s.get(..6) == Some(&[0x64, 0xff9b, 0, 0, 0, 0][..]) && !embedded(o.get(12..).unwrap_or_default()))
                || (first == 0x2002 && !embedded(o.get(2..6).unwrap_or_default())))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As the phone writes it.
    fn write(t: &UnifiedPush<'_>) -> Vec<u8> {
        cbb_core::wake::unified_push(t.url, t.p256dh, t.auth)
    }

    /// A point of P-256, uncompressed: the generator's.
    fn point() -> [u8; 65] {
        use p256::elliptic_curve::sec1::ToSec1Point as _;
        let p = p256::ProjectivePoint::GENERATOR.to_affine().to_sec1_point(false);
        p.as_bytes().try_into().unwrap()
    }

    #[test]
    fn a_unifiedpush_token_holds_the_endpoint_and_the_keys_within_its_bound() {
        let url = String::from("https://up.example.org/") + &"a".repeat(MAX_URL - 23);
        let p256dh = point();
        let auth = [6u8; 16];
        let t = UnifiedPush { url: &url, p256dh: &p256dh, auth: &auth };
        let token = write(&t);
        assert!(token.len() <= cbb_core::wake::MAX_TOKEN, "{}", token.len());
        assert_eq!(UnifiedPush::read(&token).unwrap(), t);
        let longer = String::from("https://up.example.org/") + &"a".repeat(MAX_URL - 22);
        assert!(UnifiedPush::read(&write(&UnifiedPush { url: &longer, ..t.clone() })).is_none());
        // The endpoint: https to a host name, port 443, no user.
        for good in [
            "https://ntfy.example.net/upAbc123",
            "https://up.example.org:443/x?t=1",
            "https://a-b.example.org:443",
            "https://x.io",
        ] {
            assert!(up_url(good), "{good}");
        }
        for bad in [
            "http://up.example.org/x",
            "https://",
            "https://localhost/x",
            "https://10.0.0.1/x",
            "https://192.168.1.2:443/x",
            "https://[::1]/x",
            "https://up.example.org:8080/x",
            "https://up.example.org:8443/x",
            "https://up.example.org./x",
            "https://up.example.org:/x",
            "https://user@up.example.org/x",
            "https://up.example.org/x#frag",
            "https://up.example.org/a b",
            "https://-up.example.org/x",
            "https://up..example.org/x",
            "https://up.example.org\\@evil.example/x",
        ] {
            assert!(!up_url(bad), "{bad}");
            let w = write(&UnifiedPush { url: bad, ..t.clone() });
            assert_eq!(UnifiedPush::read(&w), None, "{bad}");
        }
        // p256dh must be a point of P-256, uncompressed.
        let mut off = point();
        off[64] ^= 1;
        assert_eq!(UnifiedPush::read(&write(&UnifiedPush { p256dh: &off, ..t.clone() })), None);
        assert_eq!(UnifiedPush::read(&write(&UnifiedPush { p256dh: &[4; 65], ..t.clone() })), None);
    }

    #[test]
    fn a_host_whose_last_label_starts_with_a_digit_is_refused() {
        for bad in ["https://up.0x7f/x", "https://up.1/x", "https://example.0177/x", "https://a.9example/x"] {
            assert!(!up_url(bad), "{bad}");
        }
        for good in ["https://up.example.org/x", "https://1up.example.org/x", "https://up.example.o1/x"] {
            assert!(up_url(good), "{good}");
        }
    }

    #[test]
    fn a_token_of_huawei_holds_what_push_kit_gave_and_a_language() {
        let write = cbb_core::wake::huawei;
        let t = Huawei { token: "MAAALgE4G98B_-x.y", language: "zh-Hans-CN" };
        let token = write(t.token, t.language);
        assert_eq!(Huawei::read(&token), Some(t));
        for (token, language) in [("", "zh"), ("a", ""), ("a b", "zh"), ("a\n", "zh"), ("a", "zh_CN"), ("\u{e9}", "fr")]
        {
            assert_eq!(Huawei::read(&write(token, language)), None, "{token:?} {language:?}");
        }
        assert_eq!(Huawei::read(b"MAAALgE4G98B"), None, "not the token alone");
        let up = cbb_core::wake::unified_push("https://up.example.org/x", &point(), &[6; 16]);
        assert_eq!(Huawei::read(&up), None, "nor another's map");
    }
}
