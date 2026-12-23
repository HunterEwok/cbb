// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

@testable import CBBKit
import Crypto
import Foundation
import XCTest
#if canImport(Security)
import Security
#endif

/// The values the kit reads and hands the engine: the records' names and
/// levels, a hello's device and a key's evidence, names as Go checks them,
/// notices and the list a change of root shows, the local network's
/// addresses, and the keys that sign.
final class KitValuesTests: XCTestCase {
    private func decode<T: Decodable>(_: T.Type, _ json: String) throws -> T { try JSONDecoder().decode(T.self, from: Data(json.utf8)) }

    func testRecordsLevelsAndStores() {
        XCTAssertFalse(Records.levelAllows(Records.hardware, store: Records.rootless))
        XCTAssertTrue(Records.levelAllows(Records.proven, store: Records.proven))
        XCTAssertFalse(Records.levelAllows(Records.hardware, store: Records.file))
        XCTAssertFalse(Records.levelAllows(Records.proven, store: Records.file))
        XCTAssertTrue(Records.levelAllows(Records.hardware, store: Records.hardware))
        XCTAssertFalse(Records.levelAllows(Records.proven, store: Records.hardware))
        XCTAssertEqual(Records.store(Records.proven, role: "computer"), Records.proven)
        XCTAssertEqual(Records.store(nil, role: "phone"), Records.hardware)
        XCTAssertEqual(Records.store("tpm", role: "watch"), Records.hardware)
        XCTAssertEqual(Records.store(nil, role: "computer"), Records.file)
        XCTAssertEqual(Records.keyLevels, [Records.proven, Records.hardware])
        XCTAssertEqual(Records.keyHash(spki: Data([1])).count, 32)
        XCTAssertEqual(Records.ms(Date(timeIntervalSince1970: 1.5)), 1500)
        XCTAssertTrue(Records.ttlBounds.contains(Records.defaultTtlMS))
        XCTAssertTrue(Records.secretTtlBounds.contains(Records.defaultSecretTtlMS))
    }

    func testAHellosDeviceAndAKeysEvidence() throws {
        let good = Member.DeviceInfo(form: "laptop", osVersion: "14.2", version: "0.6.0", mac: "aa:bb:cc:dd:ee:ff")
        XCTAssertEqual(good.cleaned, good)
        XCTAssertEqual(try JSONDecoder().decode(Member.DeviceInfo.self, from: JSONEncoder().encode(good)), good)
        XCTAssertTrue(Member.DeviceInfo.forms.contains("watch"))
        XCTAssertEqual(try decode(Member.Via.self, #""universal-clipboard""#), .universalClipboard)
        XCTAssertThrowsError(try decode(Member.Via.self, #""telepathy""#))

        let e = Member.Evidence(format: Member.Evidence.android, key: Member.Evidence.member, groupTag: "tag", salt: Data([1, 2]), chain: [Data([3])])
        XCTAssertEqual(try JSONDecoder().decode(Member.Evidence.self, from: JSONEncoder().encode(e)), e)
        let outside = try decode(Member.Evidence.self, #"{"group_tag":""}"#)
        XCTAssertNil(outside.groupTag)
        XCTAssertEqual([outside.format, outside.key], ["", ""])
        XCTAssertTrue(outside.salt.isEmpty && outside.chain.isEmpty)
    }

    func testNamesAreMadeOnesEverySystemTakes() {
        XCTAssertEqual(Media.cleanName("a/b"), "a_b")
        XCTAssertEqual(Media.cleanName("CON.txt"), "CON_.txt")
        XCTAssertEqual(Media.cleanName("name."), "name._")
        XCTAssertEqual(Media.cleanName(".."), "_")
        XCTAssertEqual(Media.cleanName(""), "_")
        XCTAssertLessThanOrEqual(Media.cleanName(String(repeating: "é", count: 400)).utf8.count, Media.maxName)
        XCTAssertEqual(Media.saveName("COM\u{b9}"), "COM\u{b9}_")
        XCTAssertEqual(Media.savePath("LPT3.log"), "LPT3_.log")
        XCTAssertFalse(Media.checkName("trailing "))
        XCTAssertFalse(Media.checkName("LPT9"))
        XCTAssertTrue(Media.checkName("LPT10"))
        XCTAssertFalse(Media.checkName("a\u{7f}"))
        XCTAssertFalse(Media.checkPath(""))
    }

    func testNoticesAndTheListOfAChangeOfRoot() {
        var n = Notice()
        n.id = "n1"
        XCTAssertEqual(n.id, "n1")
        var row = ChangePreview.Row()
        row.device.id = Data([0xab, 0x01])
        XCTAssertEqual(row.id, "ab01")
    }

    func testTheHomeNetworksAddresses() {
        XCTAssertEqual(LocalAddresses.ordered(["[fd00::1]:1", "10.0.0.1:1", "[fd00::2]:2"]), ["10.0.0.1:1", "[fd00::1]:1", "[fd00::2]:2"])
        XCTAssertTrue(LocalAddresses.isHome("192.168.1.2:8764"))
        XCTAssertTrue(LocalAddresses.isHome("172.16.0.1:1"))
        XCTAssertFalse(LocalAddresses.isHome("172.32.0.1:1"))
        XCTAssertFalse(LocalAddresses.isHome("8.8.8.8:53"))
        XCTAssertFalse(LocalAddresses.isHome("010.0.0.1:1"), "a leading zero")
        XCTAssertFalse(LocalAddresses.isHome("10.0.0.1"), "no port")
        XCTAssertTrue(LocalAddresses.isHome("[fd12:3456::1]:8764"))
        XCTAssertTrue(LocalAddresses.isHome("[fc00:0:0:0:0:0:0:1]:1"))
        XCTAssertFalse(LocalAddresses.isHome("[fe80::1]:1"), "link-local")
        XCTAssertFalse(LocalAddresses.isHome("[::ffff:10.0.0.1]:1"), "IPv4 written as IPv6")
        XCTAssertFalse(LocalAddresses.isHome("[fd00::1:1"), "no closing bracket")
        XCTAssertEqual(LocalAddresses.bytes(ipv6: "::"), [UInt8](repeating: 0, count: 16))
        XCTAssertEqual(LocalAddresses.bytes(ipv6: "::1")?.last, 1)
        XCTAssertEqual(LocalAddresses.bytes(ipv6: "1:2:3:4:5:6:7:8")?.count, 16)
        XCTAssertEqual(LocalAddresses.bytes(ipv6: "::ffff:1.2.3.4")?.suffix(4), [1, 2, 3, 4])
        XCTAssertEqual(LocalAddresses.bytes(ipv6: "1:2:3:4:5:6:1.2.3.4")?.count, 16)
        for bad in ["", "1::2::3", "1:2:3", "12345::", "g::", "1:2:3:4:5:6:7:8:9", "::1.2.3", "1:2:3:4:5:6:7::8:9", String(repeating: "a", count: 46)] {
            XCTAssertNil(LocalAddresses.bytes(ipv6: bad), bad)
        }
        XCTAssertNil(LocalAddresses.octets("1.2.3"))
        XCTAssertNil(LocalAddresses.octets("1.2.3.256"))
        XCTAssertNil(LocalAddresses.split(":1"))
        XCTAssertEqual(LocalAddresses.split("[fd00::1]:2")?.0, "fd00::1")
        XCTAssertFalse(LocalAddresses.hasPort("a:0"))
        XCTAssertFalse(LocalAddresses.hasPort("a:b:1"))
        // This computer's own: home addresses only, at most four.
        let mine = LocalAddresses.current()
        XCTAssertLessThanOrEqual(mine.count, LocalAddresses.maxAddrs)
        XCTAssertTrue(mine.allSatisfy { LocalAddresses.isHome(ipv4: $0) || LocalAddresses.isHome(ipv6: $0) })
    }

    func testKeysThatSign() throws {
        struct WholeOnly: CertificateSigner {
            let k = SoftwareSigner()
            var publicKeyDER: Data { k.publicKeyDER }
            func signature(for data: Data) throws -> Data { try k.signature(for: data) }
        }
        XCTAssertThrowsError(try WholeOnly().signature(digest: Data(count: 32))) { XCTAssertTrue($0 is WholeDataOnly) }
        XCTAssertFalse(WholeDataOnly().description.isEmpty)
        XCTAssertThrowsError(try SoftwareSigner().signature(digest: Data(count: 32))) { XCTAssertTrue($0 is WholeDataOnly) }
        let k = SoftwareSigner(engine: Tools.engine)
        let digest = Data(SHA256.hash(data: Data("data".utf8)))
        let sig = try P256.Signing.ECDSASignature(derRepresentation: k.signature(digest: digest))
        XCTAssertTrue(k.key.publicKey.isValidSignature(sig, for: Data("data".utf8)))
        XCTAssertEqual(Engine.Mismatch("r").description, "the engine's answer to r does not match the request")
    }

    #if canImport(Security) && canImport(Network)
    /// A software key as a SecKey signs as the keychain's keys do, whole data and a digest.
    func testASecKeySigns() throws {
        let soft = P256.Signing.PrivateKey()
        let s = try SecKeySigner(KeychainIdentity.secKey(soft))
        XCTAssertEqual(s.publicKeyDER, soft.publicKey.derRepresentation)
        let data = Data("data".utf8)
        let whole = try P256.Signing.ECDSASignature(derRepresentation: s.signature(for: data))
        XCTAssertTrue(soft.publicKey.isValidSignature(whole, for: data))
        let digest = try P256.Signing.ECDSASignature(derRepresentation: s.signature(digest: Data(SHA256.hash(data: data))))
        XCTAssertTrue(soft.publicKey.isValidSignature(digest, for: data))
        XCTAssertEqual(KeychainIdentity.inGroup([kSecAttrLabel: "x"]).count, KeychainIdentity.accessGroup == nil ? 1 : 2)
        XCTAssertNil(try KeychainIdentity.loadKey(label: "cbb-test-no-such-key-\(UUID().uuidString)"))
    }

    /// A software key is no Secure Enclave key: its keychain item names no
    /// token, so the phone's member key that is one goes to the group as a
    /// key in a file. An item that names the enclave is one.
    func testASoftwareKeyIsNoEnclaveKey() {
        let software: [CFString: Any] = [kSecAttrKeyClass: kSecAttrKeyClassPrivate, kSecAttrLabel: "member"]
        XCTAssertEqual(KeychainIdentity.inSecureEnclave(attributes: software).yes, false)
        XCTAssertEqual(KeychainIdentity.inSecureEnclave(attributes: software).found, "no token")
        let enclave: [CFString: Any] = [kSecAttrTokenID: kSecAttrTokenIDSecureEnclave as String]
        XCTAssertEqual(KeychainIdentity.inSecureEnclave(attributes: enclave).yes, true)
    }

    /// No key under a label is no Secure Enclave key, and the answer says
    /// why for the log: the phone's member key that is none goes to the
    /// group as a key in a file, and is made again in the enclave once the
    /// phone is in no group.
    func testNoKeyIsNoEnclaveKey() {
        let got = KeychainIdentity.inSecureEnclave(label: "cbb-test-no-such-key-\(UUID().uuidString)")
        XCTAssertFalse(got.yes)
        XCTAssertTrue(got.found.hasPrefix("no key item"), got.found)
    }

    /// Removing what is stored under a label nothing has does nothing, and
    /// the key is still none.
    func testRemovingUnderAnUnknownLabel() throws {
        let label = "cbb-test-no-such-key-\(UUID().uuidString)"
        KeychainIdentity.removeKey(label: label)
        KeychainIdentity.removePublicKeys(label: label)
        KeychainIdentity.removeCertificates(label: label)
        XCTAssertNil(try KeychainIdentity.loadKey(label: label))
    }

    /// A key that needs its person opens by Face ID, Touch ID or the
    /// passcode; a key made with a password opens only by that password,
    /// which takes the person's place (D-145); a key that needs no one only
    /// signs.
    func testWhatAKeyNeedsBeforeItSigns() {
        XCTAssertEqual(KeychainIdentity.accessFlags(userPresence: false, password: false), .privateKeyUsage)
        XCTAssertEqual(KeychainIdentity.accessFlags(userPresence: true, password: false), [.privateKeyUsage, .userPresence])
        XCTAssertEqual(KeychainIdentity.accessFlags(userPresence: true, password: true), [.privateKeyUsage, .applicationPassword])
        XCTAssertEqual(KeychainIdentity.accessFlags(userPresence: false, password: true), [.privateKeyUsage, .applicationPassword])
    }
    #endif
}
