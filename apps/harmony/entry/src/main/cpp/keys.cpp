// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

#include "keys.h"

#include "der.h"

#include <huks/native_huks_api.h>
#include <huks/native_huks_param.h>
#include <huks/native_huks_type.h>

#include <sys/random.h>

#include <algorithm>
#include <chrono>
#include <cstdio>
#include <cstring>
#include <fstream>
#include <mutex>
#include <sstream>

namespace keys {

namespace {

const char memberAlias[] = "cbb-member";
const char adminAlias[] = "cbb-admin";
const char folderAlias[] = "cbb-folder";
const char ownerAlias[] = "cbb-owner";

std::string aliasOf(Which which)
{
    return which == Which::Admin ? adminAlias : memberAlias;
}

OH_Huks_Blob blobOf(const std::string &alias)
{
    return {uint32_t(alias.size()), reinterpret_cast<uint8_t *>(const_cast<char *>(alias.data()))};
}

std::string nameOf(Which which)
{
    return which == Which::Admin ? "admin key" : "member key";
}

std::string why(const char *what, const OH_Huks_Result &r)
{
    return std::string("huks: ") + what + ": " + std::to_string(r.errorCode) + (r.errorMsg ? std::string(" ") + r.errorMsg : std::string());
}

// A parameter set, freed when it goes out of scope.
class Params {
public:
    explicit Params(const OH_Huks_Param *params, uint32_t n)
    {
        if (OH_Huks_InitParamSet(&m_set).errorCode != OH_HUKS_SUCCESS)
            return;
        if (n && OH_Huks_AddParams(m_set, params, n).errorCode != OH_HUKS_SUCCESS)
            return;
        m_ok = OH_Huks_BuildParamSet(&m_set).errorCode == OH_HUKS_SUCCESS;
    }
    ~Params()
    {
        if (m_set)
            OH_Huks_FreeParamSet(&m_set);
    }
    Params(const Params &) = delete;
    Params &operator=(const Params &) = delete;
    OH_Huks_ParamSet *get() const { return m_ok ? m_set : nullptr; }

private:
    OH_Huks_ParamSet *m_set = nullptr;
    bool m_ok = false;
};

OH_Huks_Param uintParam(uint32_t tag, uint32_t v)
{
    OH_Huks_Param p{};
    p.tag = tag;
    p.uint32Param = v;
    return p;
}

// The signing parameters: ECDSA over the digest the core already made, so
// HUKS takes the 32 bytes as they are.
const OH_Huks_Param signParams[] = {
    uintParam(OH_HUKS_TAG_ALGORITHM, OH_HUKS_ALG_ECC),
    uintParam(OH_HUKS_TAG_KEY_SIZE, OH_HUKS_ECC_KEY_SIZE_256),
    uintParam(OH_HUKS_TAG_PURPOSE, OH_HUKS_KEY_PURPOSE_SIGN),
    uintParam(OH_HUKS_TAG_DIGEST, OH_HUKS_DIGEST_NONE),
};

// How long the user's consent lets the admin key sign, and how long the app
// reuses the token it got for it: a little less, so that HUKS never sees a
// token it already let lapse.
constexpr uint32_t authTimeoutSeconds = 30;
// How a reason begins when the user did not confirm (core/Keys.ets).
const char declined[] = "auth: the user did not confirm";
constexpr auto tokenReuse = std::chrono::seconds(25);

std::mutex authMu;
AuthFn authFn;
std::vector<uint8_t> lastToken;
std::chrono::steady_clock::time_point lastTokenAt;

} // namespace

namespace {

// Has a key being made serve only after the user's face, fingerprint or the
// phone's PIN, for authTimeoutSeconds after it: one prompt for an action, which
// may use the key several times. A new fingerprint or face does not void the
// key, a removed lock screen does.
void askUser(std::vector<OH_Huks_Param> *gen)
{
    gen->push_back(uintParam(OH_HUKS_TAG_USER_AUTH_TYPE,
                             OH_HUKS_USER_AUTH_TYPE_FINGERPRINT | OH_HUKS_USER_AUTH_TYPE_FACE | OH_HUKS_USER_AUTH_TYPE_PIN));
    gen->push_back(uintParam(OH_HUKS_TAG_KEY_AUTH_ACCESS_TYPE, OH_HUKS_AUTH_ACCESS_INVALID_CLEAR_PASSWORD));
    gen->push_back(uintParam(OH_HUKS_TAG_CHALLENGE_TYPE, OH_HUKS_CHALLENGE_TYPE_NONE));
    gen->push_back(uintParam(OH_HUKS_TAG_AUTH_TIMEOUT, authTimeoutSeconds));
}

// Finds the key at alias, making it the first time; admin keys ask the
// user before they sign. what names it in the log.
bool ensureAt(const std::string &aliasName, bool admin, const std::string &what, Key *key, Failure *failure)
{
    OH_Huks_Blob alias = blobOf(aliasName);
    Params empty(nullptr, 0);
    OH_Huks_Result r = OH_Huks_IsKeyItemExist(&alias, empty.get());
    if (r.errorCode == OH_HUKS_ERR_CODE_ITEM_NOT_EXIST) {
        std::vector<OH_Huks_Param> gen = {
            uintParam(OH_HUKS_TAG_ALGORITHM, OH_HUKS_ALG_ECC),
            uintParam(OH_HUKS_TAG_KEY_SIZE, OH_HUKS_ECC_KEY_SIZE_256),
            uintParam(OH_HUKS_TAG_PURPOSE, OH_HUKS_KEY_PURPOSE_SIGN | OH_HUKS_KEY_PURPOSE_VERIFY),
            uintParam(OH_HUKS_TAG_DIGEST, OH_HUKS_DIGEST_NONE),
        };
        if (admin)
            askUser(&gen);
        Params params(gen.data(), uint32_t(gen.size()));
        if (!params.get()) {
            *failure = {"The phone's keystore did not answer.", "huks: no parameter set for the " + what};
            return false;
        }
        r = OH_Huks_GenerateKeyItem(&alias, params.get(), nullptr);
        if (r.errorCode != OH_HUKS_SUCCESS) {
            *failure = {"The phone could not make its key.", why(("generate the " + what).c_str(), r)};
            return false;
        }
        key->created = true;
    } else if (r.errorCode != OH_HUKS_SUCCESS) {
        *failure = {"The phone's keystore did not answer.", why(("look for the " + what).c_str(), r)};
        return false;
    }
    uint8_t out[512];
    OH_Huks_Blob pub{sizeof(out), out};
    r = OH_Huks_ExportPublicKeyItem(&alias, empty.get(), &pub);
    if (r.errorCode != OH_HUKS_SUCCESS) {
        *failure = {"The phone's keystore did not answer.", why(("export the " + what).c_str(), r)};
        return false;
    }
    key->point = pointOf(pub.data, pub.size);
    if (key->point.empty()) {
        *failure = {"The phone's keystore gave a key CBB cannot read.",
                    "huks: the " + what + "'s public key is not a P-256 point (" + std::to_string(pub.size) + " bytes)"};
        return false;
    }
    return true;
}

} // namespace

bool ensure(Which which, Key *key, Failure *failure)
{
    return ensureAt(aliasOf(which), which == Which::Admin, nameOf(which), key, failure);
}

namespace {

bool dropAt(const std::string &name, const std::string &what, Failure *failure)
{
    Params empty(nullptr, 0);
    OH_Huks_Blob alias = blobOf(name);
    const OH_Huks_Result r = OH_Huks_DeleteKeyItem(&alias, empty.get());
    if (r.errorCode != OH_HUKS_SUCCESS && r.errorCode != OH_HUKS_ERR_CODE_ITEM_NOT_EXIST) {
        *failure = {"The phone could not delete its key.", why(("delete the " + what).c_str(), r)};
        return false;
    }
    return true;
}

} // namespace

bool drop(Which which, Failure *failure)
{
    return dropAt(aliasOf(which), nameOf(which), failure);
}

bool forget(Failure *failure)
{
    return drop(Which::Member, failure) && drop(Which::Admin, failure) && dropAt(ownerAlias, "owner's key", failure);
}

namespace {

// The folder key's file: the nonce, the sealed key and GCM's tag.
constexpr size_t maxOwnerKey = 64; // what HUKS takes at once in GCM
constexpr size_t folderKeyLen = 32, nonceLen = 12, tagLen = 16;
const char folderAAD[] = "cbb folder key";
const char ownerAAD[] = "cbb owner key";

std::vector<OH_Huks_Param> aesParams(uint32_t purpose)
{
    return {
        uintParam(OH_HUKS_TAG_ALGORITHM, OH_HUKS_ALG_AES),
        uintParam(OH_HUKS_TAG_KEY_SIZE, OH_HUKS_AES_KEY_SIZE_256),
        uintParam(OH_HUKS_TAG_PURPOSE, purpose),
        uintParam(OH_HUKS_TAG_PADDING, OH_HUKS_PADDING_NONE),
        uintParam(OH_HUKS_TAG_BLOCK_MODE, OH_HUKS_MODE_GCM),
    };
}

OH_Huks_Param blobParam(uint32_t tag, const uint8_t *data, size_t n)
{
    OH_Huks_Param p{};
    p.tag = tag;
    p.blob = {uint32_t(n), const_cast<uint8_t *>(data)};
    return p;
}

// Seals (encrypt) or opens in with the HUKS key at aliasName, nonce and, to
// open, tag; out gets the sealed bytes and the tag, or the key. aad names
// what is sealed; token is the user's consent, empty for a key without one.
OH_Huks_Result aesAt(const std::string &aliasName, const std::string &aad, const std::vector<uint8_t> &token, bool encrypt,
                     const uint8_t *nonce, const uint8_t *tag, const uint8_t *in, size_t inLen, uint8_t *out, uint32_t *outLen)
{
    std::vector<OH_Huks_Param> ps = aesParams(encrypt ? OH_HUKS_KEY_PURPOSE_ENCRYPT : OH_HUKS_KEY_PURPOSE_DECRYPT);
    ps.push_back(blobParam(OH_HUKS_TAG_NONCE, nonce, nonceLen));
    ps.push_back(blobParam(OH_HUKS_TAG_ASSOCIATED_DATA, reinterpret_cast<const uint8_t *>(aad.data()), aad.size()));
    if (!encrypt)
        ps.push_back(blobParam(OH_HUKS_TAG_AE_TAG, tag, tagLen));
    Params params(ps.data(), uint32_t(ps.size()));
    OH_Huks_Result r{};
    if (!params.get()) {
        r.errorCode = OH_HUKS_ERR_CODE_INTERNAL_ERROR;
        return r;
    }
    OH_Huks_Blob alias = blobOf(aliasName);
    uint8_t handleBytes[8] = {};
    OH_Huks_Blob handle{sizeof(handleBytes), handleBytes};
    r = OH_Huks_InitSession(&alias, params.get(), &handle, nullptr);
    if (r.errorCode != OH_HUKS_SUCCESS)
        return r;
    if (!token.empty())
        ps.push_back(blobParam(OH_HUKS_TAG_AUTH_TOKEN, token.data(), token.size()));
    Params finish(ps.data(), uint32_t(ps.size()));
    OH_Huks_Blob inBlob{uint32_t(inLen), const_cast<uint8_t *>(in)};
    OH_Huks_Blob outBlob{*outLen, out};
    r = OH_Huks_FinishSession(&handle, finish.get(), &inBlob, &outBlob);
    *outLen = outBlob.size;
    return r;
}

// The same with the folder's key.
OH_Huks_Result aesOnce(bool encrypt, const uint8_t *nonce, const uint8_t *tag, const uint8_t *in, size_t inLen, uint8_t *out,
                       uint32_t *outLen)
{
    return aesAt(folderAlias, folderAAD, {}, encrypt, nonce, tag, in, inLen, out, outLen);
}

} // namespace

bool folderKey(const std::string &path, std::vector<uint8_t> *key, Failure *failure)
{
    OH_Huks_Blob alias = blobOf(folderAlias);
    Params empty(nullptr, 0);
    OH_Huks_Result r = OH_Huks_IsKeyItemExist(&alias, empty.get());
    std::ifstream in(path, std::ios::binary);
    std::vector<uint8_t> file((std::istreambuf_iterator<char>(in)), std::istreambuf_iterator<char>());
    const bool had = in.is_open();
    in.close();
    // Without its HUKS key the file opens nothing any more: it is another
    // phone's, or the phone's keys were erased. The folder gets a new key,
    // and the engine says that the old one is lost (records/key_lost).
    if (had && r.errorCode != OH_HUKS_ERR_CODE_ITEM_NOT_EXIST) {
        // Never a new key over a file that does not open for another reason:
        // the folder's local key is wrapped with the old one.
        if (r.errorCode != OH_HUKS_SUCCESS) {
            *failure = {"The phone's keystore did not answer.", why("look for the folder's key", r)};
            return false;
        }
        if (file.size() != nonceLen + folderKeyLen + tagLen) {
            *failure = {"The phone's keystore did not answer.", "huks: the folder's key file has " + std::to_string(file.size()) + " bytes"};
            return false;
        }
        std::vector<uint8_t> out(folderKeyLen + tagLen);
        uint32_t outLen = uint32_t(out.size());
        r = aesOnce(false, file.data(), file.data() + nonceLen + folderKeyLen, file.data() + nonceLen, folderKeyLen, out.data(), &outLen);
        if (r.errorCode != OH_HUKS_SUCCESS || outLen != folderKeyLen) {
            *failure = {"The phone's keystore did not answer.", why("open the folder's key", r)};
            return false;
        }
        key->assign(out.begin(), out.begin() + folderKeyLen);
        std::fill(out.begin(), out.end(), 0);
        return true;
    }
    if (r.errorCode == OH_HUKS_ERR_CODE_ITEM_NOT_EXIST) {
        std::vector<OH_Huks_Param> gen = aesParams(OH_HUKS_KEY_PURPOSE_ENCRYPT | OH_HUKS_KEY_PURPOSE_DECRYPT);
        Params params(gen.data(), uint32_t(gen.size()));
        if (params.get()) {
            r = OH_Huks_GenerateKeyItem(&alias, params.get(), nullptr);
        } else {
            r = OH_Huks_Result{};
            r.errorCode = OH_HUKS_ERR_CODE_INTERNAL_ERROR;
        }
    }
    if (r.errorCode != OH_HUKS_SUCCESS) {
        *failure = {"The phone could not make its key.", why("make the folder's key", r)};
        return false;
    }
    std::vector<uint8_t> fresh(folderKeyLen), nonce(nonceLen);
    if (getrandom(fresh.data(), fresh.size(), 0) != ssize_t(fresh.size()) || getrandom(nonce.data(), nonce.size(), 0) != ssize_t(nonce.size())) {
        *failure = {"The phone could not make its key.", "huks: no random bytes for the folder's key"};
        return false;
    }
    std::vector<uint8_t> sealed(folderKeyLen + tagLen);
    uint32_t sealedLen = uint32_t(sealed.size());
    r = aesOnce(true, nonce.data(), nullptr, fresh.data(), fresh.size(), sealed.data(), &sealedLen);
    if (r.errorCode != OH_HUKS_SUCCESS || sealedLen != folderKeyLen + tagLen) {
        *failure = {"The phone could not make its key.", why("seal the folder's key", r)};
        return false;
    }
    // Whole or not at all: written beside, then renamed over.
    const std::string tmp = path + ".new";
    {
        std::ofstream out(tmp, std::ios::binary | std::ios::trunc);
        out.write(reinterpret_cast<const char *>(nonce.data()), std::streamsize(nonce.size()));
        out.write(reinterpret_cast<const char *>(sealed.data()), std::streamsize(sealedLen));
        if (!out.good()) {
            *failure = {"The phone could not make its key.", "huks: writing " + tmp + " failed"};
            return false;
        }
    }
    if (std::rename(tmp.c_str(), path.c_str()) != 0) {
        *failure = {"The phone could not make its key.", "huks: renaming " + tmp + " failed"};
        return false;
    }
    *key = fresh;
    std::fill(fresh.begin(), fresh.end(), 0);
    return true;
}

void setAuth(AuthFn auth)
{
    std::lock_guard<std::mutex> lock(authMu);
    authFn = std::move(auth);
}

namespace {

// The token of the user's consent for the admin key: the last one while it
// is fresh, else a new one, for which the app asks the user.
std::vector<uint8_t> consent(bool fresh, std::string *reason)
{
    AuthFn auth;
    {
        std::lock_guard<std::mutex> lock(authMu);
        if (!fresh && !lastToken.empty() && std::chrono::steady_clock::now() - lastTokenAt < tokenReuse)
            return lastToken;
        lastToken.clear();
        auth = authFn;
    }
    if (!auth) {
        *reason = "auth: no function for the user's consent";
        return {};
    }
    // The key's consent is by time, not by a challenge (CHALLENGE_TYPE_NONE).
    std::vector<uint8_t> token = auth({}, reason);
    if (!token.empty()) {
        std::lock_guard<std::mutex> lock(authMu);
        lastToken = token;
        lastTokenAt = std::chrono::steady_clock::now();
    }
    return token;
}

// One signing session; token is the consent for the admin key, empty for the
// member key.
OH_Huks_Result signOnceAt(const std::string &aliasName, const uint8_t *digest, const std::vector<uint8_t> &token, uint8_t *out,
                          uint32_t *outLen)
{
    OH_Huks_Blob alias = blobOf(aliasName);
    Params init(signParams, sizeof(signParams) / sizeof(signParams[0]));
    uint8_t handleBytes[8] = {};
    OH_Huks_Blob handle{sizeof(handleBytes), handleBytes};
    OH_Huks_Result r = OH_Huks_InitSession(&alias, init.get(), &handle, nullptr);
    if (r.errorCode != OH_HUKS_SUCCESS)
        return r;
    std::vector<OH_Huks_Param> finishParams(signParams, signParams + sizeof(signParams) / sizeof(signParams[0]));
    if (!token.empty()) {
        OH_Huks_Param t{};
        t.tag = OH_HUKS_TAG_AUTH_TOKEN;
        t.blob = {uint32_t(token.size()), const_cast<uint8_t *>(token.data())};
        finishParams.push_back(t);
    }
    Params finish(finishParams.data(), uint32_t(finishParams.size()));
    OH_Huks_Blob in{32, const_cast<uint8_t *>(digest)};
    OH_Huks_Blob sig{*outLen, out};
    r = OH_Huks_FinishSession(&handle, finish.get(), &in, &sig);
    *outLen = sig.size;
    return r;
}

OH_Huks_Result signOnce(Which which, const uint8_t *digest, const std::vector<uint8_t> &token, uint8_t *out, uint32_t *outLen)
{
    return signOnceAt(aliasOf(which), digest, token, out, outLen);
}

// A signature HUKS gave as DER, or as r||s, which it turns into DER.
bool derOf(const uint8_t *out, uint32_t outLen, std::vector<uint8_t> *der)
{
    if (outLen == 64 && out[0] != 0x30)
        *der = derSignature(out);
    else
        der->assign(out, out + outLen);
    return der->size() <= 72 && !der->empty() && (*der)[0] == 0x30;
}

} // namespace

bool sign(Which which, const uint8_t *digest, std::vector<uint8_t> *der, Failure *failure)
{
    uint8_t out[128];
    uint32_t outLen = sizeof(out);
    std::vector<uint8_t> token;
    std::string reason;
    if (which == Which::Admin) {
        token = consent(false, &reason);
        if (token.empty()) {
            *failure = {"The key did not sign without your consent.", reason};
            return false;
        }
    }
    OH_Huks_Result r = signOnce(which, digest, token, out, &outLen);
    // A reused token HUKS no longer takes: ask the user once more.
    if (which == Which::Admin &&
        (r.errorCode == OH_HUKS_ERR_CODE_KEY_AUTH_TIME_OUT || r.errorCode == OH_HUKS_ERR_CODE_KEY_AUTH_VERIFY_FAILED)) {
        token = consent(true, &reason);
        if (token.empty()) {
            *failure = {"The key did not sign without your consent.", reason};
            return false;
        }
        outLen = sizeof(out);
        r = signOnce(which, digest, token, out, &outLen);
    }
    if (r.errorCode != OH_HUKS_SUCCESS) {
        *failure = {"The phone's key did not sign.", why(("sign with the " + nameOf(which)).c_str(), r)};
        return false;
    }
    // HUKS gives ECDSA in DER; a raw r||s is turned into DER all the same.
    if (!derOf(out, outLen, der)) {
        *failure = {"The phone's key gave a signature CBB cannot read.", "huks: a signature of " + std::to_string(outLen) + " bytes"};
        return false;
    }
    return true;
}

namespace {

int32_t signFor(Which which, const uint8_t *digest, uint8_t *sig, size_t *sigLen)
{
    std::vector<uint8_t> der;
    Failure failure;
    if (!sign(which, digest, &der, &failure))
        return 1;
    std::memcpy(sig, der.data(), der.size());
    *sigLen = der.size();
    return 0;
}

// Makes the key of the group owner's keys; one left from an earlier group
// goes.
bool makeOwner(Failure *failure)
{
    if (!dropAt(ownerAlias, "owner's key", failure))
        return false;
    std::vector<OH_Huks_Param> gen = aesParams(OH_HUKS_KEY_PURPOSE_ENCRYPT | OH_HUKS_KEY_PURPOSE_DECRYPT);
    askUser(&gen);
    Params params(gen.data(), uint32_t(gen.size()));
    if (!params.get()) {
        *failure = {"The phone's keystore did not answer.", "huks: no parameter set for the owner's key"};
        return false;
    }
    OH_Huks_Blob alias = blobOf(ownerAlias);
    const OH_Huks_Result r = OH_Huks_GenerateKeyItem(&alias, params.get(), nullptr);
    if (r.errorCode != OH_HUKS_SUCCESS) {
        *failure = {"The phone could not make its key.", why("generate the owner's key", r)};
        return false;
    }
    return true;
}

} // namespace

Owner owner(bool open, const uint8_t *in, size_t inLen, uint8_t *out, size_t *outLen, std::string *details)
{
    // The sealed bytes are the nonce, the key and GCM's tag, as in the
    // folder key's file.
    const size_t room = *outLen;
    const size_t n = open ? inLen - nonceLen - tagLen : inLen;
    if ((open && inLen <= nonceLen + tagLen) || n > maxOwnerKey || room < (open ? n : nonceLen + n + tagLen)) {
        *details = "huks: the owner's key of " + std::to_string(inLen) + " bytes";
        return Owner::Failed;
    }
    std::vector<uint8_t> nonce(nonceLen);
    if (open)
        std::copy(in, in + nonceLen, nonce.begin());
    else if (getrandom(nonce.data(), nonce.size(), 0) != ssize_t(nonce.size())) {
        *details = "huks: no random bytes for the owner's key";
        return Owner::Failed;
    }
    if (Failure failure; !open && !makeOwner(&failure)) {
        *details = failure.details;
        return Owner::Failed;
    }
    std::vector<uint8_t> result(n + tagLen);
    uint32_t resultLen = 0;
    OH_Huks_Result r{};
    // A reused token that HUKS no longer takes: the user is asked once more.
    for (const bool fresh : {false, true}) {
        std::string reason;
        const std::vector<uint8_t> token = consent(fresh, &reason);
        if (token.empty()) {
            *details = reason;
            return reason.rfind(declined, 0) == 0 ? Owner::Declined : Owner::Failed;
        }
        resultLen = uint32_t(result.size());
        r = aesAt(ownerAlias, ownerAAD, token, !open, nonce.data(), open ? in + nonceLen + n : nullptr, open ? in + nonceLen : in, n,
                  result.data(), &resultLen);
        if (r.errorCode != OH_HUKS_ERR_CODE_KEY_AUTH_TIME_OUT && r.errorCode != OH_HUKS_ERR_CODE_KEY_AUTH_VERIFY_FAILED)
            break;
    }
    if (r.errorCode != OH_HUKS_SUCCESS || resultLen != (open ? n : n + tagLen)) {
        std::fill(result.begin(), result.end(), 0);
        *details = why(open ? "open the owner's key" : "seal the owner's key", r) + ", " + std::to_string(resultLen) + " bytes";
        // The screen lock was removed, or the key deleted.
        const bool lost = r.errorCode == OH_HUKS_ERR_CODE_KEY_AUTH_PERMANENTLY_INVALIDATED || r.errorCode == OH_HUKS_ERR_CODE_ITEM_NOT_EXIST;
        return lost ? Owner::Lost : Owner::Failed;
    }
    uint8_t *at = open ? out : std::copy(nonce.begin(), nonce.end(), out);
    at = std::copy(result.begin(), result.begin() + resultLen, at);
    std::fill(result.begin(), result.end(), 0);
    *outLen = size_t(at - out);
    return Owner::Done;
}

int32_t signMember(void *, const uint8_t *digest, uint8_t *sig, size_t *sigLen)
{
    return signFor(Which::Member, digest, sig, sigLen);
}

int32_t signAdmin(void *, const uint8_t *digest, uint8_t *sig, size_t *sigLen)
{
    return signFor(Which::Admin, digest, sig, sigLen);
}

} // namespace keys
