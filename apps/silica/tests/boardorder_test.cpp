// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// A copy never goes over a newer one in the clipboard, in whichever order the
// app hears of them (src/boardorder.h), run on the computer:
//   c++ -std=c++17 -Wall -Wextra -Werror apps/silica/tests/boardorder_test.cpp -o boardorder_test && ./boardorder_test

#include "../src/boardorder.h"

#include <cstdio>

namespace {

int failures = 0;

void expect(bool got, bool want, const char *what)
{
    if (got != want) {
        std::printf("FAIL %s\n", what);
        ++failures;
    }
}

} // namespace

int main()
{
    {
        BoardOrder o;
        expect(o.put(2), true, "a copy goes in");
        expect(o.put(1), false, "an older copy stays out");
        expect(o.put(2), true, "the same copy goes in again");
    }
    {
        BoardOrder o;
        expect(o.sent(2, o.writes()), false, "nothing went over the user's own");
        expect(o.put(1), false, "an older copy that comes late does not cover it");
    }
    {
        BoardOrder o;
        std::uint64_t before = o.writes();
        expect(o.put(1), true, "another's copy goes over the user's own");
        expect(o.sent(2, before), true, "which is newer and comes back");
        before = o.writes();
        expect(o.put(4), true, "a newer copy goes in");
        expect(o.sent(3, before), false, "and stays");
    }
    std::puts(failures ? "failed" : "ok");
    return failures ? 1 : 0;
}
