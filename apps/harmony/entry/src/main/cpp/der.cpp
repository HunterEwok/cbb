// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

#include "der.h"

namespace keys {

std::vector<uint8_t> pointOf(const uint8_t *spki, size_t len)
{
    // A P-256 SubjectPublicKeyInfo ends with the BIT STRING of the point:
    // 03 42 00 04 X Y, 65 bytes of point after the unused-bits byte.
    if (len >= 65 + 3 && spki[len - 65] == 0x04 && spki[len - 66] == 0x00 && spki[len - 67] == 0x42 && spki[len - 68] == 0x03)
        return std::vector<uint8_t>(spki + len - 65, spki + len);
    // A bare point, as some versions export it.
    if (len == 65 && spki[0] == 0x04)
        return std::vector<uint8_t>(spki, spki + len);
    return {};
}

} // namespace keys
