// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Which copy of the group the pasteboard has, by its place (Copy.place), which
// grows from copy to copy. The event of a copy that came and the answer to
// one made here reach the app in either order, and an image takes a while to
// fetch: a copy never goes over a newer one, however late the app hears of
// it. The write follows the answer at once, with nothing awaited between.
export class BoardOrder {
  private place: number = 0;
  // How many copies of the group went into the pasteboard: note it before
  // reading the pasteboard to send it.
  writes: number = 0;

  // Whether a copy goes in now: not when one newer than the copy at the
  // place over is there.
  put(over: number): boolean {
    if (this.place > over) {
      return false;
    }
    this.place = over;
    this.writes++;
    return true;
  }

  // What the pasteboard held when writes was before is the group's copy at
  // the place at now. Whether it has to go back there, since an older copy
  // went over it meanwhile.
  sent(at: number, before: number): boolean {
    if (this.place > at) {
      return false;
    }
    this.place = at;
    return this.writes !== before;
  }
}
