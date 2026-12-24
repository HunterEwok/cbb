// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The native module's byte helpers (src/main/cpp/der.cpp) on the host:
//   c++ -std=c++17 -I src/main/cpp src/main/cpp/der.cpp src/test/cpp/der_test.cpp -o der_test && ./der_test

#include "der.h"

#include <cstdio>
#include <vector>

namespace {

int failures = 0;

void expect(bool ok, const char *what)
{
    if (!ok) {
        std::fprintf(stderr, "FAIL: %s\n", what);
        ++failures;
    }
}

std::vector<uint8_t> bytes(std::initializer_list<int> b)
{
    std::vector<uint8_t> out;
    for (const int x : b)
        out.push_back(uint8_t(x));
    return out;
}

void points()
{
    // The SubjectPublicKeyInfo header of a P-256 key, then its point.
    std::vector<uint8_t> spki = bytes({0x30, 0x59, 0x30, 0x13, 0x06, 0x07, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x02, 0x01, 0x06, 0x08,
                                       0x2a, 0x86, 0x48, 0xce, 0x3d, 0x03, 0x01, 0x07, 0x03, 0x42, 0x00});
    std::vector<uint8_t> point(65, 0x22);
    point[0] = 0x04;
    spki.insert(spki.end(), point.begin(), point.end());
    expect(keys::pointOf(spki.data(), spki.size()) == point, "the point of an SPKI");
    expect(keys::pointOf(point.data(), point.size()) == point, "a bare point");
    spki[spki.size() - 66] = 0x01;
    expect(keys::pointOf(spki.data(), spki.size()).empty(), "a BIT STRING with unused bits");
    expect(keys::pointOf(point.data(), 64).empty(), "a short point");
}

} // namespace

int main()
{
    points();
    if (failures)
        return 1;
    std::puts("ok");
    return 0;
}
