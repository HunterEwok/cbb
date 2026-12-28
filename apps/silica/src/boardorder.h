// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

#pragma once

#include <cstdint>

// Which copy of the group the phone's clipboard has, by its place
// (Copy.place), which grows from copy to copy. The event of a copy that came
// and the answer to one made here reach the app in either order, and an image
// takes a while to fetch: a copy never goes over a newer one, however late the
// app hears of it. All of it runs on the GUI thread.
class BoardOrder
{
public:
    // How many copies of the group went into the clipboard: note it before
    // reading the clipboard to send it.
    std::uint64_t writes() const { return m_writes; }

    // Whether a copy goes in now: not when one newer than the copy at the
    // place over is there.
    bool put(std::uint64_t over)
    {
        if (m_place > over)
            return false;
        m_place = over;
        ++m_writes;
        return true;
    }

    // What the clipboard held when writes() was before is the group's copy at
    // the place at now. Whether it has to go back there, since an older copy
    // went over it meanwhile.
    bool sent(std::uint64_t at, std::uint64_t before)
    {
        if (m_place > at)
            return false;
        m_place = at;
        return m_writes != before;
    }

private:
    std::uint64_t m_place = 0;
    std::uint64_t m_writes = 0;
};
