// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

.pragma library

// The changes of the tiles' arrangement (docs/apps.md, "Collections and the
// order of the tiles") as the engine's DevicesArrange, for the items that
// Member::tiles gives.

// How an operation names the item.
function ref(item) {
    return item.kind === "device" ? { device: item.device.id } : { collection: item.id }
}

// Whether the item is this phone: it stays first, and no arrangement holds it.
function mine(item) {
    return item.kind === "device" && item.device.self === true
}

// A collection's devices as items of its level.
function items(devices) {
    return devices.map(function(d) { return { kind: "device", device: d } })
}

// The item goes before the other, or to the end of its level without one.
function before(item, other) {
    return { move: other ? { item: ref(item), before: ref(other) } : { item: ref(item) } }
}

// The move of level[index] to "start", "earlier", "later" or "end" of its
// level, or null when it is there already.
function move(level, index, to) {
    var last = level.length - 1
    switch (to) {
    case "start": return index === 0 ? null : before(level[index], level[0])
    case "earlier": return index === 0 ? null : before(level[index], level[index - 1])
    case "later": return index === last ? null : before(level[index], level[index + 2])
    case "end": return index === last ? null : before(level[index])
    }
    return null
}

// The collections of the view.
function collections(view) {
    return view.filter(function(i) { return i.kind === "collection" })
}

// The collection with the ID id in the view, or null.
function find(view, id) {
    return collections(view).filter(function(c) { return c.id === id })[0] || null
}

// How many of a collection's devices are online, this phone counting.
function online(devices) {
    return devices.filter(function(d) { return d.online || d.self }).length
}
