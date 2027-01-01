// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

@testable import CBBKit
import Crypto
import Foundation
import XCTest
#if canImport(LocalAuthentication)
import LocalAuthentication
#endif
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

    func testNotices() {
        var n = Notice()
        n.id = "n1"
        XCTAssertEqual(n.id, "n1")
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
    /// which takes the person's place; a key that needs no one only
    /// signs.
    func testWhatAKeyNeedsBeforeItSigns() {
        XCTAssertEqual(KeychainIdentity.accessFlags(userPresence: false, password: false), .privateKeyUsage)
        XCTAssertEqual(KeychainIdentity.accessFlags(userPresence: true, password: false), [.privateKeyUsage, .userPresence])
        XCTAssertEqual(KeychainIdentity.accessFlags(userPresence: true, password: true), [.privateKeyUsage, .applicationPassword])
        XCTAssertEqual(KeychainIdentity.accessFlags(userPresence: false, password: true), [.privateKeyUsage, .applicationPassword])
    }

    /// A key asked of the Secure Enclave is there or nowhere: the system
    /// refuses one to a program without the app's keychain, as these tests
    /// are, and no key in software takes its place.
    func testAKeyIsInTheEnclaveOrNowhere() throws {
        for (person, password) in [(false, nil), (true, nil), (false, Data("password".utf8))] as [(Bool, Data?)] {
            let label = "cbb-test-enclave-\(UUID().uuidString)"
            if let made = try? KeychainIdentity.makeKey(label: label, secureEnclave: true, userPresence: person, password: password) {
                let attributes = SecKeyCopyAttributes(made) as? [CFString: Any] ?? [:]
                SecItemDelete([kSecValueRef: made] as CFDictionary)
                XCTAssertTrue(KeychainIdentity.inSecureEnclave(attributes: attributes).yes)
            }
            XCTAssertNil(try KeychainIdentity.loadKey(label: label))
        }
    }

    /// The context that opens a key by its password asks no one.
    func testThePasswordsContextAsksNoOne() throws {
        let context = try KeychainIdentity.context(password: Data("password".utf8)) as? LAContext
        XCTAssertEqual(context?.interactionNotAllowed, true)
        XCTAssertEqual(context?.isCredentialSet(.applicationPassword), true)
    }

    /// The member folder's key: the one that is kept, or a new one that is
    /// kept from then on, and none while the keychain does not answer.
    func testTheFoldersKey() {
        final class Keychain {
            var status = errSecItemNotFound
            var key: Data?
            var takes = errSecSuccess
            /// What another start of the app keeps meanwhile.
            var other: Data?
            var added = 0
            var keeper: AppFolder.Keeper {
                AppFolder.Keeper(read: { (self.status, self.status == errSecSuccess ? self.key : nil) }, add: { key in
                    self.added += 1
                    if self.other == nil, self.takes != errSecSuccess { return self.takes }
                    (self.status, self.key) = (errSecSuccess, self.other ?? key)
                    return self.other == nil ? errSecSuccess : errSecDuplicateItem
                })
            }
        }
        let new = Keychain()
        let key = AppFolder.key(new.keeper)
        XCTAssertEqual(key.count, 32)
        XCTAssertNotEqual(key, Data(count: 32))
        XCTAssertEqual(AppFolder.key(new.keeper), key, "the next start has the same one")
        XCTAssertEqual(new.added, 1)
        XCTAssertNotEqual(AppFolder.key(Keychain().keeper), key)

        let locked = Keychain()
        locked.status = errSecInteractionNotAllowed
        XCTAssertEqual(AppFolder.key(locked.keeper), Data())
        XCTAssertEqual(locked.added, 0, "no key is made over one the keychain could not read")

        let second = Keychain()
        second.other = Data(repeating: 7, count: 32)
        XCTAssertEqual(AppFolder.key(second.keeper), second.other, "the key that was kept first")

        let full = Keychain()
        full.takes = errSecParam
        XCTAssertEqual(AppFolder.key(full.keeper), Data(), "a key that nobody keeps opens nothing later")

        let short = Keychain()
        (short.status, short.key) = (errSecSuccess, Data(count: 31))
        XCTAssertEqual(AppFolder.key(short.keeper), Data())
        XCTAssertEqual(short.added, 0)
    }
    #endif

    /// Typed digits are the core's own reading of them, in any script that it knows.
    func testTypedDigits() {
        for text in ["49082273", "4908 2273", "4908\u{a0}2273", "٤٩٠٨ ٢٢٧٣", "۴۹۰۸-۲۲۷۳", "४९०८२२७३"] {
            XCTAssertEqual(typedDigits(text), "49082273", text)
        }
        for text in ["", "cbb://watch?aB3_", "4908x2273"] { XCTAssertNil(typedDigits(text), text) }
    }
}
