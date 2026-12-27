// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The hello of Google Chrome 159 on a computer, as `tools/clienthello` takes
//! it from the browser; chrome.json beside this file holds what it took.

use super::Slot::{Cipher, Group, Signature, Version};
use super::Value::{Grease, Is};
use super::{Body, Extension, Template};

pub(super) static CHROME: Template = Template {
    ciphers: &[
        Grease(Cipher),
        Is(0x1301), // TLS_AES_128_GCM_SHA256
        Is(0x1302), // TLS_AES_256_GCM_SHA384
        Is(0x1303), // TLS_CHACHA20_POLY1305_SHA256
        // The suites of TLS 1.2, only named.
        Is(0xc02b),
        Is(0xc02f),
        Is(0xc02c),
        Is(0xc030),
        Is(0xcca9),
        Is(0xcca8),
        Is(0xc013),
        Is(0xc014),
        Is(0x009c),
        Is(0x009d),
        Is(0x002f),
        Is(0x0035),
    ],
    extensions: &[
        // server_name
        Extension { kind: 0x0000, body: Body::Own, answerable: true },
        // extended_master_secret
        Extension { kind: 0x0017, body: Body::Fixed(&[]), answerable: true },
        // renegotiation_info
        Extension { kind: 0xff01, body: Body::Fixed(&[0]), answerable: true },
        // supported_groups
        Extension {
            kind: 0x000a,
            body: Body::Long(&[
                Grease(Group),
                Is(0x11ec), // X25519MLKEM768
                Is(0x001d), // X25519
                Is(0x0017), // P-256
                Is(0x0018), // P-384
            ]),
            answerable: true,
        },
        // ec_point_formats
        Extension { kind: 0x000b, body: Body::Fixed(&[1, 0]), answerable: true },
        // session_ticket
        Extension { kind: 0x0023, body: Body::Fixed(&[]), answerable: true },
        // application_layer_protocol_negotiation
        Extension { kind: 0x0010, body: Body::Own, answerable: true },
        // status_request
        Extension { kind: 0x0005, body: Body::Fixed(&[1, 0, 0, 0, 0]), answerable: true },
        // signature_algorithms
        Extension {
            kind: 0x000d,
            body: Body::Long(&[
                Grease(Signature),
                Is(0x0904), // ML-DSA-44, only named
                Is(0x0905), // ML-DSA-65, only named
                Is(0x0906), // ML-DSA-87, only named
                Is(0x0403), // ECDSA on P-256 with SHA-256
                Is(0x0804), // RSA-PSS with SHA-256
                Is(0x0401), // RSA PKCS #1 with SHA-256, for certificates
                Is(0x0503), // ECDSA on P-384 with SHA-384
                Is(0x0805), // RSA-PSS with SHA-384
                Is(0x0501), // RSA PKCS #1 with SHA-384, for certificates
                Is(0x0806), // RSA-PSS with SHA-512
                Is(0x0601), // RSA PKCS #1 with SHA-512, for certificates
            ]),
            answerable: false,
        },
        // signed_certificate_timestamp
        Extension { kind: 0x0012, body: Body::Fixed(&[]), answerable: true },
        // key_share
        Extension { kind: 0x0033, body: Body::KeyShares, answerable: true },
        // psk_key_exchange_modes
        Extension { kind: 0x002d, body: Body::Fixed(&[1, 1]), answerable: false },
        // supported_versions; TLS 1.2 is only named
        Extension { kind: 0x002b, body: Body::Short(&[Grease(Version), Is(0x0304), Is(0x0303)]), answerable: true },
        // cookie, for a server that asked for it
        Extension { kind: 0x002c, body: Body::Own, answerable: false },
        // compress_certificate: Brotli
        Extension { kind: 0x001b, body: Body::Fixed(&[2, 0, 2]), answerable: false },
        // application_settings for HTTP/2, only named: a server that takes it
        // waits for settings that CBB does not have
        Extension { kind: 0x44cd, body: Body::Fixed(&[0, 3, 2, b'h', b'2']), answerable: false },
        // trust_anchors
        Extension { kind: 0xca34, body: Body::Fixed(&TRUST_ANCHORS), answerable: true },
        // encrypted_client_hello
        Extension { kind: 0xfe0d, body: Body::EncryptedHello, answerable: true },
    ],
};

/// The numbers (relative OIDs) of the certificate authorities that Chrome says
/// it trusts, each behind its length.
const TRUST_ANCHORS: [u8; 186] = [
    0x00, 0xb8, // the length of the list
    0x05, 0x82, 0xdf, 0x13, 0x02, 0x01, 0x05, 0x82, 0xdf, 0x13, 0x02, 0x06, 0x05, 0x82, 0xdf, 0x13, 0x02, 0x0d, 0x05,
    0x82, 0xdf, 0x13, 0x02, 0x0e, 0x05, 0x82, 0xdf, 0x13, 0x02, 0x0f, 0x05, 0x82, 0xdf, 0x13, 0x02, 0x12, 0x05, 0x82,
    0xdf, 0x13, 0x02, 0x13, 0x05, 0x82, 0xdf, 0x13, 0x02, 0x14, 0x08, 0x83, 0x9a, 0x64, 0x8c, 0x9b, 0x2d, 0x01, 0x07,
    0x08, 0x83, 0x9a, 0x64, 0x8c, 0x9b, 0x2d, 0x01, 0x08, 0x08, 0x83, 0x9a, 0x64, 0x8c, 0x9b, 0x2d, 0x01, 0x09, 0x08,
    0x83, 0x9a, 0x64, 0x8c, 0x9b, 0x2d, 0x01, 0x0a, 0x08, 0x83, 0x9a, 0x64, 0x8c, 0x9b, 0x2d, 0x01, 0x0b, 0x08, 0x83,
    0x9a, 0x64, 0x8c, 0x9b, 0x2d, 0x01, 0x0c, 0x08, 0x83, 0x9a, 0x64, 0x8c, 0x9b, 0x2d, 0x01, 0x0d, 0x08, 0x83, 0x9a,
    0x64, 0x8c, 0x9b, 0x2d, 0x01, 0x12, 0x08, 0x83, 0x9a, 0x64, 0x8c, 0x9b, 0x2d, 0x01, 0x13, 0x04, 0xd6, 0x79, 0x09,
    0x01, 0x04, 0xd6, 0x79, 0x09, 0x04, 0x04, 0xd6, 0x79, 0x09, 0x05, 0x04, 0xd6, 0x79, 0x09, 0x06, 0x04, 0xd6, 0x79,
    0x09, 0x07, 0x04, 0xd6, 0x79, 0x09, 0x08, 0x04, 0xd6, 0x79, 0x09, 0x0a, 0x04, 0xd6, 0x79, 0x09, 0x0b, 0x04, 0xd6,
    0x79, 0x09, 0x0c, 0x04, 0xd6, 0x79, 0x09, 0x0d, 0x04, 0xd6, 0x79, 0x09, 0x0f,
];
