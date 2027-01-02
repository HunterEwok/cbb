// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The key store of the tests: it says of itself what the test asks for, a phone
// with a secure element and a PIN or one with its key in a file, and keeps
// nothing once the test is over.
#include "phone.h"

#include "platform/keystore.h"

#include <QCryptographicHash>

namespace {

QByteArray memberKey, sealed;
bool held;

} // namespace

TestKeys testKeys;

void TestKeys::clear()
{
    *this = TestKeys();
    memberKey.clear();
    sealed.clear();
    held = false;
}

namespace KeyStore {

QString store()
{
    return testKeys.hardware ? QStringLiteral("hardware") : QStringLiteral("file");
}

Key ensure()
{
    Key key;
    if (testKeys.broken) {
        key.failure = {QStringLiteral("No key."), QStringLiteral("test: broken")};
        return key;
    }
    key.state = State::Ready;
    key.created = memberKey.isEmpty();
    if (key.created)
        memberKey = QByteArray(1, 4) + QByteArray(64, 7);
    key.publicKey = memberKey;
    return key;
}

Owner owner(bool open, const QByteArray &in, QByteArray *out, Failure *, bool *pinNeeded)
{
    *pinNeeded = false;
    if (testKeys.pin && !held) {
        *pinNeeded = true;
        return Owner::Failed;
    }
    if (open && in != sealed)
        return Owner::Lost;
    // Its own inverse, which is enough to tell the two apart.
    *out = in;
    for (char &c : *out)
        c = char(c ^ 0x5a);
    if (!open)
        sealed = *out;
    return Owner::Done;
}

PinStatus adminPin()
{
    PinStatus s;
    if (testKeys.failing) {
        s.failure = {QStringLiteral("No answer."), QStringLiteral("test: failing")};
        return s;
    }
    s.state = !testKeys.pin ? PinState::None : testKeys.triesLeft == 0 ? PinState::Locked : testKeys.is.isEmpty() ? PinState::NotSet : PinState::Set;
    s.triesLeft = testKeys.triesLeft;
    s.fewLeft = s.triesLeft < 7;
    s.lastTry = s.triesLeft == 1;
    return s;
}

PinResult enterAdminPin(const QByteArray &pin, PinStatus *after, Failure *failure)
{
    if (testKeys.failing) {
        *failure = {QStringLiteral("No answer."), QStringLiteral("test: failing")};
        *after = adminPin();
        return PinResult::Failed;
    }
    if (testKeys.triesLeft > 0 && testKeys.is.isEmpty())
        testKeys.is = pin;
    const bool right = testKeys.triesLeft > 0 && pin == testKeys.is;
    if (right) {
        testKeys.triesLeft = 7;
        held = true;
    } else if (testKeys.triesLeft > 0) {
        --testKeys.triesLeft;
    }
    *after = adminPin();
    return right ? PinResult::Right : testKeys.triesLeft == 0 ? PinResult::Locked : PinResult::Wrong;
}

PinResult changeAdminPin(const QByteArray &old, const QByteArray &pin, PinStatus *after, Failure *failure)
{
    const PinResult r = enterAdminPin(old, after, failure);
    if (r == PinResult::Right)
        testKeys.is = pin;
    return r;
}

bool adminPinHeld()
{
    return held;
}

void dropAdminPin()
{
    held = false;
}

void keepAdminPin(bool kept)
{
    testKeys.kept = kept;
    testKeys.timesKept += kept ? 1 : 0;
}

bool forget(Failure *failure)
{
    if (testKeys.failing) {
        *failure = {QStringLiteral("Not erased."), QStringLiteral("test: failing")};
        return false;
    }
    memberKey.clear();
    sealed.clear();
    return true;
}

QByteArray folderKey(Failure *)
{
    return testKeys.hardware ? QCryptographicHash::hash("folder", QCryptographicHash::Sha256) : QByteArray();
}

} // namespace KeyStore
