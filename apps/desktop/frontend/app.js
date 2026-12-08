// SPDX-License-Identifier: AGPL-3.0-only
// The tray app's window: the two switches (sync and sync over the internet),
// the group's devices as tiles, a list or orbits around this computer, a
// device's card beside them (docs/apps.md, "The tray app"). It asks the Go side (desk.go) for the
// state every few seconds; every action goes through the Go side too.

import { Call } from "/wails/runtime.js";
import { themes, spacing } from "./tokens.js";

const call = (method, ...args) => Call.ByName("main.Desk." + method, ...args);
const $ = (id) => document.getElementById(id);

let state = null;
let selected = null;
// The collection whose page is open, the tile being dragged (docs/apps.md,
// "Collections and the order of the tiles"), and Home's search and filter
// once there are many devices. Tiles move by a drag at any time; holding
// one without moving, or its context menu, opens its menu.
let opened = null;
let dragging = null;
let query = "";
let filter = null;
let tr = {};
let lang = "";

// t translates an English text; %s and %d take the arguments in order, and
// %1$s, %2$d by their place, for a translation that puts them in another order.
function t(s, ...args) {
  const out = tr[s] ?? s;
  let next = 0;
  return out.replace(/%(?:(\d+)\$)?[sd]/g, (_, place) => String(args[place ? place - 1 : next++] ?? ""));
}

async function loadLanguage(l) {
  if (l === lang) return;
  lang = l;
  tr = {};
  if (l !== "en") {
    try {
      tr = await (await fetch(`l10n/${l}.json`)).json();
    } catch (e) {
      console.error("l10n", e);
    }
  }
  document.documentElement.lang = l;
  // Arabic and Hebrew lay the window out right to left.
  document.documentElement.dir = ["ar", "he"].includes(l) ? "rtl" : "ltr";
  for (const el of document.querySelectorAll("[data-t]")) {
    el.dataset.en ??= el.textContent;
    el.textContent = t(el.dataset.en);
  }
  for (const el of document.querySelectorAll("[data-t-title]")) {
    el.title = t(el.dataset.tTitle);
    el.setAttribute("aria-label", el.title);
  }
}

// The colours and the shape of the chosen theme, dark or light, as the phones.
const darkQuery = matchMedia("(prefers-color-scheme: dark)");

function applyTheme() {
  const s = state?.settings ?? {};
  const theme = themes.find((th) => th.name === s.theme) ?? themes[0];
  const dark = s.appearance === "dark" || (s.appearance !== "light" && darkQuery.matches);
  const p = dark ? theme.dark : theme.light;
  const st = theme.style;
  const root = document.documentElement.style;
  const alpha = (hex, a) => hex + Math.round(a * 255).toString(16).padStart(2, "0");
  root.setProperty("--background", p.background);
  root.setProperty("--surface", p.surface);
  root.setProperty("--grid", p.grid);
  root.setProperty("--text", p.text);
  root.setProperty("--text-dim", p.textDim);
  root.setProperty("--accent", p.accent);
  root.setProperty("--on-accent", p.onAccent);
  root.setProperty("--danger", p.danger);
  root.setProperty("--glass", dark ? alpha(p.surface, 0.78) : "#FFFFFFDB");
  root.setProperty("--soft", alpha(p.accent, dark ? 0.16 : 0.1));
  root.setProperty("--line", p.line);
  root.setProperty("color-scheme", dark ? "dark" : "light");
  for (const k of ["button", "card", "tile", "chip"]) root.setProperty(`--radius-${k}`, st["radius" + k[0].toUpperCase() + k.slice(1)] + "px");
  root.setProperty("--stroke", st.stroke + "px");
  root.setProperty("--off-style", st.dashedOff ? "dashed" : "solid");
  document.documentElement.dataset.material = st.material;
  document.documentElement.dataset.grid = String(st.grid);
  for (const [k, v] of Object.entries(spacing)) root.setProperty(`--spacing-${k}`, v + "px");
}
darkQuery.addEventListener("change", applyTheme);

// What a device is: its form from its hello, else its role and system.
const kinds = {
  laptop: "Laptop", desktop: "Computer", phone: "Phone", tablet: "Tablet", tv: "TV", board: "Board",
  server: "Server", router: "Router", console: "Game console", watch: "Watch", retro: "Retro computer", other: "Device",
};

// can says whether d is a member with the capability c: admin, dials or hub.
export const can = (d, c) => d.role === "member" && (d.caps ?? []).includes(c);

export function kindOf(d) {
  if (d.form && kinds[d.form]) return d.form;
  if (d.role === "phone") return "phone";
  if (d.os === "none") return "board";
  if (d.role === "watch") return "watch";
  if (d.os === "macos") return "laptop";
  if (["ios", "android", "aurora", "sailfish", "harmonyos"].includes(d.os)) return "phone";
  return "desktop";
}

const systems = {
  linux: "Linux", windows: "Windows", macos: "macOS", ios: "iOS", android: "Android", aurora: "Aurora OS", sailfish: "Sailfish OS", harmonyos: "HarmonyOS", watchos: "watchOS", wearos: "Wear OS",
};

export function systemWithVersion(d) {
  const s = systems[d.os];
  if (!s) return d.os_version ?? "";
  if (!d.os_version) return s;
  return d.os === "linux" ? d.os_version : `${s} ${d.os_version}`;
}

// The kinds' outlines on a grid of 24, as the Android app draws them.
const shapes = {
  laptop: '<rect x="4" y="5" width="16" height="11" rx="1.5"/><path d="M2 19h20"/>',
  desktop: '<rect x="3" y="4" width="18" height="12" rx="1.5"/><path d="M12 16v4M8 20h8"/>',
  phone: '<rect x="7" y="2.5" width="10" height="19" rx="2.5"/><path d="M10.5 18.5h3"/>',
  tablet: '<rect x="4.5" y="2.5" width="15" height="19" rx="2"/><path d="M10.5 18.5h3"/>',
  tv: '<rect x="2.5" y="5" width="19" height="12" rx="1.5"/><path d="M8 20.5h8M9 2l3 3 3-3"/>',
  board: '<rect x="6" y="6" width="12" height="12" rx="1.5"/><rect x="9.5" y="9.5" width="5" height="5" rx=".8"/>' +
    '<path d="M9 2.5V6M12 2.5V6M15 2.5V6M9 18v3.5M12 18v3.5M15 18v3.5M2.5 9H6M2.5 12H6M2.5 15H6M18 9h3.5M18 12h3.5M18 15h3.5"/>',
  server: '<rect x="4" y="3.5" width="16" height="7" rx="1.5"/><rect x="4" y="13.5" width="16" height="7" rx="1.5"/>' +
    '<circle cx="8" cy="7" r="1" fill="currentColor"/><circle cx="8" cy="17" r="1" fill="currentColor"/>',
  router: '<rect x="3" y="12" width="18" height="8" rx="1.5"/><path d="M7 12L5 4M17 12l2-8"/>' +
    '<circle cx="7.5" cy="16" r="1" fill="currentColor"/><circle cx="11" cy="16" r="1" fill="currentColor"/>',
  console: '<rect x="2.5" y="7" width="19" height="11" rx="5"/><path d="M7 10.5v4M5 12.5h4"/>' +
    '<circle cx="15.5" cy="11" r="1" fill="currentColor"/><circle cx="17.5" cy="13.5" r="1" fill="currentColor"/>',
  watch: '<rect x="7" y="6" width="10" height="12" rx="3"/><path d="M9 6l.5-3.5M15 6l-.5-3.5M9 18l.5 3.5M15 18l-.5 3.5"/>',
  retro: '<rect x="2" y="7" width="20" height="10" rx="1.5"/><path d="M7 14h10"/>' +
    [6, 9, 12, 15, 18].map((x) => `<circle cx="${x}" cy="10.5" r=".8" fill="currentColor"/>`).join(""),
  other: '<rect x="4" y="7" width="16" height="13" rx="1.5"/><path d="M4 11h16M9 3.5L4 7M15 3.5l5 3.5M9 3.5h6"/>',
};

// The buttons' icons, drawn as the devices' glyphs: a text symbol sits where
// its font puts it, which is off the button's centre in the fallback fonts
// Windows draws such symbols with.
const icons = {
  tiles: '<rect x="4" y="4" width="6.5" height="6.5" rx="1.5"/><rect x="13.5" y="4" width="6.5" height="6.5" rx="1.5"/>' +
    '<rect x="4" y="13.5" width="6.5" height="6.5" rx="1.5"/><rect x="13.5" y="13.5" width="6.5" height="6.5" rx="1.5"/>',
  list: '<path d="M5 6.5h14M5 12h14M5 17.5h14"/>',
  orbit: '<circle cx="12" cy="12" r="8"/><circle cx="12" cy="12" r="2.5"/>',
  arrange: '<path d="M8 19V5M4.5 8.5L8 5l3.5 3.5M16 5v14M12.5 15.5L16 19l3.5-3.5"/>',
  add: '<path d="M12 5v14M5 12h14"/>',
  settings: '<path d="M10.61 5.14L10.85 2.47L13.15 2.47L13.39 5.14L15.87 6.17L17.93 4.45L19.55 6.07L17.83 8.13L18.86 10.61' +
    'L21.53 10.85L21.53 13.15L18.86 13.39L17.83 15.87L19.55 17.93L17.93 19.55L15.87 17.83L13.39 18.86L13.15 21.53L10.85 21.53' +
    'L10.61 18.86L8.13 17.83L6.07 19.55L4.45 17.93L6.17 15.87L5.14 13.39L2.47 13.15L2.47 10.85L5.14 10.61L6.17 8.13L4.45 6.07' +
    'L6.07 4.45L8.13 6.17Z"/><circle cx="12" cy="12" r="3"/>',
  back: '<path d="M14.5 5.5L8 12l6.5 6.5"/>',
  close: '<path d="M6.5 6.5l11 11M17.5 6.5l-11 11"/>',
  more: ['6', '12', '18'].map((y) => `<circle cx="12" cy="${y}" r="1.2" fill="currentColor"/>`).join(""),
  // The two switches: sync (a house) and sync over the internet (a globe).
  house: '<path d="M3.5 11L12 4l8.5 7"/><path d="M6 9.5V20h12V9.5"/><path d="M10 20v-5.5h4V20"/>',
  globe: '<circle cx="12" cy="12" r="8.5"/><path d="M3.5 12h17M12 3.5c2.5 2.6 3.6 5.4 3.6 8.5s-1.1 5.9-3.6 8.5c-2.5-2.6-3.6-5.4-3.6-8.5s1.1-5.9 3.6-8.5z"/>',
  // The mute button in a tile's corner.
  speaker: '<path d="M4 9h4l5-4v14l-5-4H4z"/><path d="M16.5 9a4 4 0 0 1 0 6"/>',
  "speaker-off": '<path d="M4 9h4l5-4v14l-5-4H4z"/><path d="M16 9l5 6M21 9l-5 6"/>',
  auto: '<circle cx="12" cy="12" r="8"/><path d="M12 4v16" /><path d="M12 4a8 8 0 0 1 0 16z" fill="currentColor"/>',
  moon: '<path d="M19.5 14.5A8 8 0 0 1 9.5 4.5a8 8 0 1 0 10 10z"/>',
  sun: '<circle cx="12" cy="12" r="4"/><path d="M12 2.5v2M12 19.5v2M2.5 12h2M19.5 12h2M5.3 5.3l1.4 1.4M17.3 17.3l1.4 1.4M5.3 18.7l1.4-1.4M17.3 6.7l1.4-1.4"/>',
};

const icon = (name, size = 18) => `<svg class="icon-svg" width="${size}" height="${size}" viewBox="0 0 24 24" fill="none" ` +
  `stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${icons[name]}</svg>`;

for (const el of document.querySelectorAll("[data-icon]")) el.innerHTML = icon(el.dataset.icon);

function glyph(d, size = 44) {
  const on = d.online || d.self;
  return `<span class="glyph${on ? " on" : ""}" style="width:${size}px;height:${size}px" aria-hidden="true">` +
    `<svg width="${size * 0.56}" height="${size * 0.56}" viewBox="0 0 24 24" fill="none" stroke="currentColor" ` +
    `stroke-width="1.8" stroke-linecap="round">${shapes[kindOf(d)]}</svg></span>`;
}

// How a hub's tunnel hides: plain WireGuard, AmneziaWG or VLESS, which
// strict networks' two switches set: networks that block VPNs (AmneziaWG)
// and networks that let only the web through (VLESS, over AmneziaWG).
const hubTunnel = (a) => a?.vless ? "vless" : a?.obfuscated ? "obfuscate" : "plain";
// The tunnel after a switch: VLESS goes only with AmneziaWG.
const tunnelAfter = (sw, on) => sw === "web" ? (on ? "vless" : "obfuscate") : (on ? "obfuscate" : "plain");

// noHub says why d cannot be a hub, "" when it can: never a phone (D-134),
// never a member without the cap hub, a watch or a computer without root, and a
// computer only as the root or an admin with the hub power.
function noHub(d, me) {
  const never = { phone: "A phone is never a hub.", watch: "A watch is never a hub." }[d.role];
  if (never) return t(never);
  if (!can(d, "hub")) return t("This device is never a hub.");
  if (d.store === "rootless") return t("It runs without administrator rights, so it is never a hub.");
  if (d.frozen) return t("It is frozen: an admin unfreezes it first.");
  // A hub that reads the copies is the root or an admin; an admin makes any
  // other computer a hub that only passes them on.
  if (d.self && (!d.may_hub || d.forward_only)) return t("Only the group's main device or an admin is a hub that reads the copies; an admin makes this computer a hub that only passes them on.");
  if (!d.self && !me?.admin) return t("Only an admin makes another device a hub.");
  return "";
}

// hubLine is on every device's page: whether it is a hub and what this
// computer may do about it, or why it can never be one.
function hubLine(d, me) {
  const busy = state.busy ? "disabled" : "";
  if (d.self ? state.status?.away?.hub : d.hub) {
    const stop = me?.admin || d.self ? `<button data-action="unhub" class="danger" ${busy}>${esc(t("Stop being the hub"))}</button>` : "";
    return `<div class="card actions"><div class="line"><span>${esc(t("This is the group's hub"))}</span></div>${stop}</div>`;
  }
  // Making a device the hub is in the advanced settings: the hub is
  // chosen by itself.
  if (!state.settings.advanced) return "";
  const why = noHub(d, me);
  if (why) return `<div class="card actions"><button disabled>${esc(t("Make it a hub"))}</button><p class="dim small">${esc(why)}</p></div>`;
  if (d.may_hub && !d.forward_only) return `<div class="card actions"><button data-action="hub" ${busy}>${esc(t("Make it a hub that reads the copies"))}</button></div>`;
  return `<div class="card actions"><button data-action="hub-forward" ${busy}>${esc(t("Make it a hub that only passes them on"))}</button></div>`;
}

// The servers on the internet in Settings, as the Mac app has them: this
// hub's strict networks and its forwarder, and the group's blind relay,
// which the main device sets. Each server is the project's (cbb.tools,
// filled in) or the user's own (its address and key); the forwarder is the
// project's from the start, the relay off until the main device picks one.
function serversBox() {
  const a = state.status?.away;
  if (!state.status?.group || state.status?.removed) return "";
  const me = state.devices?.find((x) => x.self);
  const busy = state.busy ? "disabled" : "";
  const pick = (attr, value, label, on, off) =>
    `<button type="button" role="radio" data-server="${attr}-${value}" aria-checked="${on}" ${off ? "disabled" : ""}>${esc(label)}</button>`;
  let h = "";
  if (a?.hub) {
    const cur = hubTunnel(a);
    const project = a.forwarder?.project !== false;
    h += `<h3>${esc(t("Strict networks"))}</h3>` +
      `<label class="switch"><input type="checkbox" data-strict="vpn" ${cur !== "plain" ? "checked" : ""} ${busy}> <span>${esc(t("Networks that block VPNs (AmneziaWG)"))}</span></label>` +
      `<label class="switch"><input type="checkbox" data-strict="web" ${cur === "vless" ? "checked" : ""} ${cur === "plain" || busy ? "disabled" : ""}> <span>${esc(t("Networks that let only the web through (VLESS)"))}</span></label>` +
      `<h3>${esc(t("Forwarder"))}</h3>` +
      `<div class="segmented" role="radiogroup">${pick("forwarder", "project", t("Project server"), project, state.busy)}${pick("forwarder", "own", t("Your own server"), !project, state.busy)}</div>` +
      `<div class="line"><span class="dim">${esc(t("Address"))}</span><span class="value mono">${esc(project ? "cbb.tools" : a.forwarder?.endpoint ?? "")}</span></div>` +
      // The project's forwarder does not answer and the list of its entry
      // points has expired (docs/protocol.md, section 16).
      (a.forwarder?.entries_stale ? `<p class="small">⚠ ${esc(t("The list of the project's entry points is out of date, and the forwarder does not answer on the ways this device knows. Update CBB on a computer of the group, or import a new list there with cbb global entries import; the group passes it on."))}</p>` : "") +
      `<p><button type="button" class="link small" data-server="terms">${esc(t("Terms of the project's servers"))}</button></p>`;
  }
  const r = a?.relay;
  const relay = !r ? "off" : r.project ? "project" : "own";
  const root = !!me?.root;
  h += `<h3>${esc(t("Blind relay"))}</h3>` +
    `<div class="segmented" role="radiogroup">${pick("relay", "off", t("Off"), relay === "off", !root || state.busy)}` +
    `${pick("relay", "project", t("Project server"), relay === "project", !root || state.busy)}${pick("relay", "own", t("Your own server"), relay === "own", !root || state.busy)}</div>` +
    (r ? `<div class="line"><span class="dim">${esc(t("Address"))}</span><span class="value mono">${esc(r.project ? "cbb.tools" : r.endpoint)}</span></div>` : "") +
    `<p class="dim small">${esc(root ? t("For a group without a hub: the devices meet at the relay from the internet. Off by default.") : t("The group's main device sets the relay for every device."))}</p>`;
  return h;
}

// server acts on a choice in Settings' servers.
async function server(choice) {
  const a = state.status?.away;
  switch (choice) {
    case "terms":
      await call("OpenTerms").catch((e) => console.error("OpenTerms", e));
      return;
    case "forwarder-project":
      if (a?.forwarder?.project === false) await act("SetHub", hubTunnel(a), "default", "");
      break;
    case "forwarder-own": {
      const text = await ask(t("Change the forwarder"), t("Your own forwarder's address and key, as cbb forward prints them, with a space between; leave it empty for the project's forwarder at cbb.tools."), t("Save"), "");
      if (text === null) break;
      const [addr, key, extra] = text.trim().split(/\s+/).filter(Boolean);
      if (extra || (addr && !key)) {
        $("message").textContent = t("Give the forwarder's address and its key, such as 203.0.113.9:8764 and the key cbb forward prints.");
        break;
      }
      await act("SetHub", hubTunnel(a), addr ?? "default", key ?? "");
      break;
    }
    case "relay-off":
      if (a?.relay) await act("SetRelay", "off", "");
      break;
    case "relay-project":
      if (a?.relay?.project) break;
      if (await ask(t("Meet at this relay?"), relayLearns(), t("Meet at this relay"))) await act("SetRelay", "default", "");
      break;
    case "relay-own": {
      const text = await ask(t("Meet at this relay?"), relayLearns() + "\n\n" + t("Your own relay's address and key, as cbb relay prints them, with a space between."), t("Meet at this relay"), "");
      if (text === null) break;
      const [addr, key, extra] = text.trim().split(/\s+/).filter(Boolean);
      if (!addr || !key || extra) {
        $("message").textContent = t("Give the relay's address with its port and its key, as cbb relay prints them.");
        break;
      }
      await act("SetRelay", addr, key);
      break;
    }
  }
  renderSettings();
}

// What a relay learns, which the person reads before the group meets there.
const relayLearns = () => t("The clipboard stays encrypted end to end between the devices: the relay cannot read it or pose as a device. It does learn, while the devices use it, which devices of the group are online and their internet addresses, and which of them talk to each other, when and how much they send. A hub of the group's own lets none of this out. Use a relay you run yourself, or one whose operator you trust with this.");

const esc = (s) => String(s ?? "").replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);
const dot = (on) => `<span class="dot${on ? " on" : ""}"></span>`;

// render draws the whole window from the state.
function render() {
  const s = state;
  const others = s.devices.filter((d) => !d.self);
  const inGroup = !s.problem && s.status && s.status.group && !s.status.removed;
  // This computer counts too, online as it is the one in front of the user.
  const online = s.devices.filter((d) => d.online || d.self).length;
  $("headline").textContent = s.problem ? t("The service does not answer")
    : !inGroup ? t("Connect Beyond Borders") : t("%d of %d online", online, s.devices.length);
  $("tag").textContent = inGroup ? s.status.group : "";
  renderSwitches(inGroup);
  renderAlerts(inGroup ? s.status : undefined);
  if ($("why-dialog").open) renderWhy();
  // The servers in Settings follow the status, open or not.
  $("servers-box").innerHTML = serversBox();
  for (const b of document.querySelectorAll("[data-layout]")) b.setAttribute("aria-checked", String(b.dataset.layout === s.settings.layout));
  $("layouts").hidden = $("add").hidden = !inGroup;
  $("message").textContent = s.message ?? "";
  $("message").hidden = !s.message || !inGroup;
  $("leaving").hidden = !s.leavingNow;

  // The details first: the orbits fit the room they leave.
  renderDetail();
  const box = $("devices");
  box.classList.toggle("fixed", inGroup && others.length > 0 && s.settings.layout === "orbit");
  if (s.problem) {
    box.innerHTML = `<div class="notice"><div class="big">⚠</div><h2>${esc(t("The service does not answer"))}</h2><p class="dim">${esc(s.problem)}</p></div>`;
  } else if (s.status?.removed) {
    // The service keeps a removed computer's group: joining again needs it to leave first.
    box.innerHTML = `<div class="notice"><div class="big">⧉</div><h2>${esc(t("This computer was removed from the group"))}</h2>` +
      `<p class="dim">${esc(t("Its members refuse it. Leave the group here to join this group again or another one."))}</p>` +
      `<p><button class="accent" id="leave" ${state.busy ? "disabled" : ""}>${esc(t("Leave the group"))}</button></p>` +
      (state.message ? `<p class="dim">${esc(state.message)}</p>` : "") + `</div>`;
  } else if (!inGroup) {
    // The start window: a group made here, one joined, or a lost group
    // claimed with its recovery key.
    const busy = state.busy ? "disabled" : "";
    box.innerHTML = `<div class="notice start"><span class="logo" aria-hidden="true"></span><h2>${esc(t("Connect Beyond Borders"))}</h2>` +
      `<div class="start-buttons"><button class="accent" id="create" ${busy}>${esc(t("Create a group"))}</button>` +
      `<button class="glass" id="join" ${busy}>${esc(t("Join a group"))}</button>` +
      `<button class="glass" id="join-invite" ${busy}>${esc(t("Join with an invitation"))}</button></div>` +
      `<p><button class="link small" id="recovery">${esc(t("Recovery key"))}</button></p>` +
      // Out of a group the toast is hidden: what failed says why here.
      (state.message ? `<p class="dim" id="join-message">${esc(state.message)}</p>` : "") + `</div>`;
  } else if (others.length === 0) {
    box.innerHTML = `<div class="notice"><div class="big">＋</div><h2>${esc(t("No other devices yet"))}</h2><p class="dim">${esc(t("Add one with the + button."))}</p></div>`;
  } else if (s.settings.layout === "orbit" && !searching() && !opened) {
    // The orbit keeps the group's order.
    renderOrbit(box, others);
  } else {
    renderArranged(box, others);
  }
}

// renderSwitches draws the two switches in the header: the house for sync
// on this computer, the globe for sync over the internet, which waits while
// sync is off (docs/design.md, "Sync on and off").
function renderSwitches(inGroup) {
  $("switches").hidden = !inGroup;
  if (!inGroup) return;
  const st = state.status;
  const on = st.mode !== "own";
  const sync = $("sync");
  sync.setAttribute("aria-pressed", String(on));
  sync.disabled = state.busy;
  const syncText = on ? t("Sync is on") : st.sync_until_ms ? t("Sync off until %s", clock(st.sync_until_ms)) : t("Sync off");
  sync.title = syncText;
  sync.setAttribute("aria-label", syncText);
  const away = st.away;
  const globe = $("away");
  globe.setAttribute("aria-pressed", String(!!away));
  globe.disabled = state.busy || (!on && !away);
  const awayText = away ? t("Internet is on") : on ? t("Internet is off") : t("Internet waits while sync is off");
  globe.title = awayText;
  globe.setAttribute("aria-label", awayText);
  const badge = $("away-badge");
  badge.hidden = !away;
  if (!away) return;
  const bad = !away.hub && away.error;
  badge.textContent = away.hub ? t("hub") : away.through ? t("through the tunnel") : bad ? t("hub unreachable") : t("local network");
  badge.classList.toggle("bad", !!bad);
  badge.title = away.error ?? "";
}

// The devices as tiles or a list: in the user's order with the
// collections, a collection's page, or flat while a search or a filter is
// on (more than 12 devices).
// What the group's records stop and what ends it, from cbb status
// (docs/protocol.md, section 10, "Stopping the exchange"): on the group's
// root, cbb resolve for two histories and removing an admin for the others.
function renderAlerts(st) {
  const box = $("alerts");
  const lines = st ? alertLines(st) : [];
  const notices = (st?.notices ?? []).map((n) => [n, noticeText(n)]).filter(([, text]) => text);
  box.hidden = lines.length === 0 && notices.length === 0 && !st?.update;
  const root = state.devices.find((x) => x.self)?.root;
  box.innerHTML = "";
  // The newest release the group passed around, when this computer runs
  // an older one, as a card on top.
  if (st?.update) {
    const card = document.createElement("div");
    card.className = "update";
    const p = document.createElement("p");
    p.textContent = t("CBB %s is out.", st.update);
    if (st.update_command) {
      // A package manager installed CBB here and updates it: its command,
      // to copy into a terminal.
      const how = document.createElement("div");
      const run = document.createElement("p");
      run.className = "small";
      run.textContent = t("To install it, run in a terminal:");
      const code = document.createElement("code");
      code.textContent = st.update_command;
      how.append(p, run, code);
      card.append(how);
    } else {
      const b = document.createElement("button");
      b.className = "accent";
      b.id = "update";
      b.textContent = t("Update to %s", st.update);
      b.disabled = state.busy;
      card.append(p, b);
    }
    box.append(card);
  }
  for (const l of lines) {
    const p = document.createElement("p");
    p.className = l.newer ? "alert newer" : "alert";
    p.textContent = "⚠ " + l.text;
    box.append(p);
    if (l.unmute) {
      // A muted admin or root ends its own mute; another computer waits.
      const me = state.devices.find((x) => x.self);
      if (!me?.admin) continue;
      const row = document.createElement("div");
      row.className = "buttons";
      const b = document.createElement("button");
      b.className = "glass";
      b.textContent = t("Unmute");
      b.disabled = state.busy;
      b.onclick = () => act("Unmute", me.id);
      row.append(b);
      box.append(row);
      continue;
    }
    if (!l.resolve && l.remove.length === 0) continue;
    if (!root) {
      const d = document.createElement("p");
      d.className = "dim";
      d.textContent = t("The group's main device decides.");
      box.append(d);
      continue;
    }
    const row = document.createElement("div");
    row.className = "buttons";
    if (l.resolve) {
      const b = document.createElement("button");
      b.className = "glass";
      b.textContent = t("Void both histories");
      b.disabled = state.busy;
      b.onclick = async () => {
        if (await ask(t("Void both histories?"), t("Records signed with a stolen key are gone too; the device whose key it was signs its own again by itself."), t("Void both histories"))) await act("Resolve");
      };
      row.append(b);
    }
    for (const name of l.remove) {
      const b = document.createElement("button");
      b.className = "glass danger";
      b.textContent = t("Remove %s", name);
      b.disabled = state.busy;
      b.onclick = async () => {
        if (await ask(t("Remove %s?", name), t("It will no longer sync with your devices. To add it again, pair it again."), t("Remove"))) await act("Remove", name);
      };
      row.append(b);
    }
    box.append(row);
  }
  // The member's notices about the group: a sentence each, and Hide where
  // the user may hide it.
  for (const [n, text] of notices) {
    const row = document.createElement("div");
    row.className = "notice-line";
    const p = document.createElement("p");
    p.textContent = "ⓘ " + text;
    row.append(p);
    // A refusal whose switch the user can turn on here: Allow.
    if (n.kind === "refused" && ["paste_off", "enter_off", "console_off", "hub_off"].includes(n.args?.why)) {
      const b = document.createElement("button");
      b.className = "glass";
      b.textContent = t("Allow");
      b.disabled = state.busy;
      b.onclick = () => act("Lift", n.args.why, n.id);
      row.append(b);
    }
    if (n.dismissable) {
      const b = document.createElement("button");
      b.className = "glass";
      b.textContent = t("Hide");
      b.disabled = state.busy;
      b.onclick = () => act("Dismiss", n.id);
      row.append(b);
    }
    box.append(row);
  }
}

// The member's notice n in a sentence (docs/apps.md, "Notices"), with the
// devices by name; null for a kind this app does not show.
function noticeText(n) {
  const a = n.args ?? {};
  const device = a.device ? (state.devices.find((d) => d.id === a.device)?.name ?? a.device) : "";
  switch (n.kind) {
    case "change_arriving": return t("A change of the group's main device is on its way.");
    case "removals_waiting": return t("Removals wait until every admin has seen them.");
    case "root_room_waiting": return t("Removals that wait for admins fill %s of the main device's room for records: bring those admins online.", `${a.percent ?? 0}%`);
    case "ack_owed": return t("This computer has a removal to confirm; it does so with your next admin action.");
    case "frozen_holding": return t("The frozen admin %s holds removals back: unfreeze it or remove it.", device);
    case "checkpoint_stuck": return t("The main device's records wait for records no device has passed on.");
    case "refused": return refusalText(a);
    // The device is gone from the list: its name comes with the notice.
    case "device_left": return t("%s left the group.", a.name ?? device);
    case "returned_after_removal": return t("%s was removed before the main device changed, and counts again now: remove it again if it should not be in the group.", device);
    default: return null;
  }
}

// A command this computer refused, as refusals.go words it for the
// notification.
function refusalText(a) {
  const by = a.by ?? "";
  switch (a.why) {
    case "paste_off": return t("%s tried to paste here, and remote paste is off on this computer.", by);
    case "enter_off": return t("%s tried to paste with Enter or line breaks, which this computer does not take.", by);
    case "console_off": return t("%s tried to paste into a text console, and pasting into consoles is off on this computer.", by);
    case "app_closed": return t("%s tried to paste here while the CBB app was closed. Keep it open to take pastes.", by);
    case "hub_off": return t("%s tried to make this computer a hub, and admins may not do that here yet.", by);
    case "action_off": return t("%s asked for a quick action that is off here. Turn it on with sudo cbb action enable.", by);
    case "action_key_in_file": return t("%s asked for a quick action that runs here only for devices whose keys are in hardware.", by);
    default: return t("This computer refused a command from %s.", by);
  }
}

// A time of day, or a date and a time when it is not today.
function clock(ms) {
  const at = new Date(ms), now = new Date();
  return at.toDateString() === now.toDateString()
    ? at.toLocaleTimeString(lang, { hour: "2-digit", minute: "2-digit" })
    : at.toLocaleString(lang, { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" });
}

// muteUntil says how long a device's mute lasts.
const muteUntil = (ms) => ms ? t("Muted until %s", clock(ms)) : t("Muted until an admin unmutes it");

// pickTime asks for how long, in the mute dialog; it resolves to the
// milliseconds, 0 for until it is ended, or null.
function pickTime(title, text, forever) {
  return new Promise((resolve) => {
    const dlg = $("mute-dialog");
    $("mute-title").textContent = title;
    $("mute-text").textContent = text;
    $("mute-forever").textContent = forever;
    // A close event comes later than the close itself: one left over from
    // the last time finds the dialog open again and is not this one's.
    dlg.onclose = () => { if (!dlg.open) resolve(dlg.returnValue === "" || dlg.returnValue === "cancel" ? null : Number(dlg.returnValue)); };
    dlg.returnValue = "";
    dlg.showModal();
  });
}

// The alerts of a status: a sentence each, whether cbb resolve ends it, and
// the devices whose removal does.
function alertLines(st) {
  const out = [];
  if (st.muted) out.push({ text: st.muted_until_ms
    ? t("An admin muted this computer until %s: its copies do not reach the group.", clock(st.muted_until_ms))
    : t("An admin muted this computer: its copies do not reach the group until an admin unmutes it."), unmute: true, remove: [] });
  if (st.stop === "full") out.push({ text: t("The group is stopped: its devices exchange only their records, no clipboard, until the group's main device decides."), remove: [] });
  if (st.stop === "secrets") out.push({ text: t("The group sends no secrets until its owner decides."), remove: [] });
  for (const c of st.conflicts ?? []) {
    const who = c.devices?.length ? c.devices.join(", ") : t("devices unknown here");
    if (c.kind === "two_histories") out.push({ text: t("%s signed two histories with one key, as a stolen key or a restore from a backup would.", who), resolve: true, remove: [] });
    if (c.kind === "admins") out.push({ text: t("Admins removed or froze each other without seeing it: %s. The main device removes one of them.", who), remove: c.devices ?? [] });
  }
  if (st.newer > 0) out.push({ text: t("The group holds %d records of a later version: update CBB to read them.", st.newer), newer: true, remove: [] });
  return out;
}

function renderArranged(box, others) {
  const list = state.settings.layout === "list";
  // This computer is a tile as the others are: first until it is moved.
  const byId = new Map(state.devices.map((d) => [d.id, d]));
  let head = "";
  if (others.length > 12) {
    head += `<div class="search"><input class="field" id="search" type="search" placeholder="${esc(t("Search devices"))}" ` +
      `aria-label="${esc(t("Search devices"))}" value="${esc(query)}">` +
      [["online", t("Online")], ["attention", t("Needs attention")]].map(([f, label]) =>
        `<button class="chip" data-filter="${f}" aria-pressed="${filter === f}">${esc(label)}</button>`).join("") + `</div>`;
  }
  let body;
  if (searching()) {
    const q = query.trim().toLowerCase();
    const found = state.devices.filter((d) => (!q || d.name.toLowerCase().includes(q) || systemWithVersion(d).toLowerCase().includes(q)) &&
      (filter !== "online" || d.online) && (filter !== "attention" || d.frozen));
    body = found.length === 0 ? `<p class="dim">${esc(t("No devices match."))}</p>`
      : list ? `<div class="list">${found.map((d) => deviceRow(d)).join("")}</div>`
        : `<div class="tiles">${found.map((d) => deviceTile(d)).join("")}</div>`;
  } else if (opened) {
    const c = collectionOf(opened);
    if (!c) {
      // A collection that a move emptied goes away, and so does its page.
      opened = null;
      return renderArranged(box, others);
    }
    const ds = c.devices.map((id) => byId.get(id)).filter(Boolean);
    const level = "c:" + c.id;
    head = `<div class="collection-head"><button class="icon" id="collection-back" title="${esc(t("Back"))}" aria-label="${esc(t("Back"))}">${icon("back")}</button>` +
      `<h2>${esc(c.name)}</h2><button class="glass" data-menu="c:${esc(c.id)}" data-level="top">${esc(t("Menu"))}</button></div>` + head;
    body = ds.length === 0 ? `<p class="dim">${esc(t("Drag devices here, or add them with Move to collection in a device's menu."))}</p>`
      : list ? `<div class="list">${ds.map((d) => deviceRow(d, level)).join("")}</div>`
        : `<div class="tiles">${ds.map((d) => deviceTile(d, level)).join("")}</div>`;
  } else {
    const items = (state.arranged ?? []).filter((it) => it.collection || byId.has(it.device));
    if (list) {
      body = `<div class="list">${items.map((it) => {
        if (!it.collection) return deviceRow(byId.get(it.device), "top");
        const c = it.collection, ds = c.devices.map((id) => byId.get(id)).filter(Boolean);
        return collectionRow(c, ds) + ds.map((d) => deviceRow(d, "c:" + c.id, true)).join("");
      }).join("")}</div>`;
    } else {
      body = `<div class="tiles">${items.map((it) => it.collection
        ? collectionTile(it.collection, it.collection.devices.map((id) => byId.get(id)).filter(Boolean))
        : deviceTile(byId.get(it.device), "top")).join("")}</div>`;
    }
  }
  // The search keeps the focus and the cursor across a redraw.
  const typing = document.activeElement?.id === "search";
  box.innerHTML = head + body;
  if (typing) {
    const input = $("search");
    input.focus();
    input.setSelectionRange(query.length, query.length);
  }
}

const searching = () => state.devices.filter((d) => !d.self).length > 12 && (query.trim() !== "" || filter !== null);
const collectionOf = (id) => (state.arranged ?? []).find((it) => it.collection?.id === id)?.collection;

// cell wraps a tile or a row that can be dragged, and held or opened with
// the context menu for its menu; level is the order it moves in ("top", or
// "c:" and a collection's ID), absent where nothing moves.
function cell(ref, level, name, inner) {
  if (!level) return inner;
  return `<div class="cell" data-ref="${esc(ref)}" data-level="${esc(level)}" data-name="${esc(name)}" draggable="true">${inner}</div>`;
}

// The mutes asked for and not yet answered, by device: the tile shows the
// new state at once and goes back only when the change is refused.
const pendingMute = new Map();

// shownMuted says whether d's tile shows it muted: the answer still
// awaited, else its mute; for this computer, its sync turned off.
function shownMuted(d) {
  if (pendingMute.has(d.id)) return pendingMute.get(d.id);
  return d.self ? state.status?.mode === "own" : !!d.muted;
}

// mayMute says whether this computer mutes d from its tile: its own sync
// always, another device only as an admin.
const mayMute = (d) => d.self || !!state.devices.find((x) => x.self)?.admin;

// muteLabel is what the corner button says it is.
function muteLabel(d, muted) {
  if (d.self) return !muted ? t("Sync is on") : state.status?.sync_until_ms ? t("Sync off until %s", clock(state.status.sync_until_ms)) : t("Sync off");
  return muted ? t("Unmute") : t("Mute");
}

// muteCorner is the small button in a tile's corner (docs/apps.md, "Muting
// from the tile"): a click holds until undone, a right click or a hold
// picks a time.
function muteCorner(d, muted) {
  const label = muteLabel(d, muted);
  return `<button class="mute-corner${muted ? " on" : ""}" data-mute="${esc(d.id)}" aria-pressed="${muted}" ` +
    `aria-label="${esc(label + ", " + d.name)}" title="${esc(label)}"><span>${icon(muted ? "speaker-off" : "speaker", 14)}</span></button>`;
}

// setMute mutes d, or unmutes it, for ms (0 for until undone): this
// computer's sync, or another device for the group.
async function setMute(d, on, ms) {
  pendingMute.set(d.id, on);
  try {
    if (d.self) await act("SetSync", "", !on, ms);
    else if (on) await act("Mute", d.id, ms);
    else await act("Unmute", d.id);
  } finally {
    pendingMute.delete(d.id);
    render();
  }
}

// muteFor asks for how long, then mutes d.
async function muteFor(d) {
  const ms = d.self
    ? await pickTime(t("Turn sync off?"), t("The clipboard is then this computer's own."), t("Until I turn it on"))
    : await pickTime(t("Mute %s?", d.name), t("Its copies do not reach the group until then; it still takes the group's copies. Any admin unmutes it."), t("Until an admin unmutes it"));
  if (ms !== null) await setMute(d, true, ms);
}

function deviceTile(d, level) {
  const muted = shownMuted(d), corner = mayMute(d);
  const offText = d.self && muted ? muteLabel(d, true) : null;
  return cell("d:" + d.id, level, d.name, `<div class="tile-box">` +
    `<button class="tile${d.id === selected ? " selected" : ""}${muted ? " muted" : ""}${corner ? " cornered" : ""}" data-id="${esc(d.id)}">` +
    `<span class="top">${glyph(d)}${dot(d.online || d.self)}</span><span class="name">${esc(d.name)}</span>` +
    `<span class="dim small">${esc([systems[d.os], d.muted && t("muted")].filter(Boolean).join(" · "))}${offText ? `${systems[d.os] || d.muted ? " · " : ""}<span class="danger-text">${esc(offText)}</span>` : ""}</span>` +
    (d.self ? `<span class="dim small">${esc(t("This computer"))}</span>` : "") + `</button>` +
    (corner ? muteCorner(d, muted) : "") + `</div>`);
}

function deviceRow(d, level, inside) {
  return cell("d:" + d.id, level, d.name, `<button class="row${d.id === selected ? " selected" : ""}${inside ? " inside" : ""}" data-id="${esc(d.id)}">${glyph(d, 32)}` +
    `<span class="name">${esc(d.name)}</span><span class="dim">${esc([systemWithVersion(d), d.self && t("This computer"), d.muted && t("muted")].filter(Boolean).join(" · "))}</span>${dot(d.online || d.self)}</button>`);
}

// A collection as a tile: up to four of its devices' icons, its name and
// how many are online, with a mark when one of them needs attention.
function collectionTile(c, ds) {
  const online = ds.filter((d) => d.online).length, attention = ds.some((d) => d.frozen);
  const icons = [0, 1, 2, 3].map((i) => ds[i] ? glyph(ds[i], 20) : `<span class="glyph-gap"></span>`).join("");
  const label = attention ? t("collection, %d of %d online, needs attention", online, ds.length) : t("collection, %d of %d online", online, ds.length);
  return cell("c:" + c.id, "top", c.name, `<button class="tile collection" data-open="${esc(c.id)}" aria-label="${esc(c.name + ", " + label)}">` +
    `<span class="top"><span class="minis">${icons}</span>${attention ? '<span class="attention">!</span>' : ""}</span>` +
    `<span class="name">${esc(c.name)}</span><span class="dim small">${esc(ds.length ? t("%d of %d online", online, ds.length) : t("Drag devices here"))}</span></button>`);
}

// A collection in the list: a header with its name and how many are online.
function collectionRow(c, ds) {
  const online = ds.filter((d) => d.online).length;
  return cell("c:" + c.id, "top", c.name, `<button class="row section" data-open="${esc(c.id)}"><span class="name">${esc(c.name)}</span>` +
    `${ds.some((d) => d.frozen) ? '<span class="attention">!</span>' : ""}<span class="dim">${esc(t("%d of %d online", online, ds.length))}</span></button>`);
}

// The refs of a level, in order.
function levelRefs(level) {
  if (level === "top") return (state.arranged ?? []).map((it) => it.collection ? "c:" + it.collection.id : "d:" + it.device);
  return (collectionOf(level.slice(2))?.devices ?? []).map((id) => "d:" + id);
}

const refJSON = (ref) => ref.startsWith("c:") ? { collection: ref.slice(2) } : { device: ref.slice(2) };

// move puts ref before before (a ref, or null for the end of its level).
const move = (ref, before) => arrange({ op: "move", item: refJSON(ref), before: before ? refJSON(before) : null });

async function arrange(op) {
  try {
    await call("Arrange", op);
  } catch (e) {
    console.error("arrange", e);
  }
  await refresh();
}

// moveBy moves the tile by steps within its level: -1 earlier, 1 later,
// -Infinity to the start, Infinity to the end.
function moveBy(ref, level, steps) {
  const refs = levelRefs(level), i = refs.indexOf(ref);
  if (i < 0) return;
  if (steps === -Infinity) return i > 0 && move(ref, refs[0]);
  if (steps === Infinity) return i + 1 < refs.length && move(ref, null);
  if (steps < 0) return i > 0 && move(ref, refs[i - 1]);
  return i + 1 < refs.length && move(ref, refs[i + 2] ?? null);
}

// A tile's menu: every change a drag makes, and Move to collection.
function openMenu(ref, level) {
  const refs = levelRefs(level), i = refs.indexOf(ref);
  const items = [];
  if (ref.startsWith("d:")) {
    const id = ref.slice(2);
    for (const it of state.arranged ?? []) {
      if (it.collection && !it.collection.devices.includes(id)) items.push([JSON.stringify({ op: "into", device: id, collection: it.collection.id }), t("Move to %s", it.collection.name)]);
    }
    items.push(["new", t("New collection…")]);
    if ((state.arranged ?? []).some((it) => it.collection?.devices.includes(id))) items.push([JSON.stringify({ op: "out", device: id }), t("Take out of collection")]);
  } else {
    items.push(["rename", t("Rename collection…")]);
    items.push([JSON.stringify({ op: "ungroup", collection: ref.slice(2) }), t("Ungroup")]);
  }
  if (i > 0) items.push(["start", t("Move to start")], ["earlier", t("Move earlier")]);
  if (i >= 0 && i + 1 < refs.length) items.push(["later", t("Move later")], ["end", t("Move to end")]);
  if (state.custom && level === "top") items.push([JSON.stringify({ op: "reset" }), t("Back to the group's order")]);
  const dlg = $("tile-menu");
  $("tile-menu-items").innerHTML = items.map(([v, label]) => `<button value="${esc(v)}" class="glass">${esc(label)}</button>`).join("");
  dlg.returnValue = "";
  dlg.onclose = () => { if (!dlg.open) menuChoice(dlg.returnValue, ref, level); };
  dlg.showModal();
}

async function menuChoice(v, ref, level) {
  switch (v) {
    case "": case "cancel": return;
    case "start": return moveBy(ref, level, -Infinity);
    case "earlier": return moveBy(ref, level, -1);
    case "later": return moveBy(ref, level, 1);
    case "end": return moveBy(ref, level, Infinity);
    case "new": {
      const name = await ask(t("New collection"), t("The collection is kept on this computer only."), t("Save"), "");
      if (name?.trim()) await arrange({ op: "new", name: name.trim(), devices: [ref.slice(2)] });
      return;
    }
    case "rename": {
      const c = collectionOf(ref.slice(2));
      const name = await ask(t("Rename collection"), t("The collection is kept on this computer only."), t("Save"), c?.name ?? "");
      if (name?.trim()) await arrange({ op: "rename", collection: ref.slice(2), name: name.trim() });
      return;
    }
  }
  await arrange(JSON.parse(v));
}

// The drag: a device dropped on a collection goes into it, and a tile
// dropped on another of its level takes its place.
document.addEventListener("dragstart", (e) => {
  const c = e.target.closest?.(".cell[draggable]");
  if (!c) return;
  dragging = { ref: c.dataset.ref, level: c.dataset.level };
  e.dataTransfer.effectAllowed = "move";
  e.dataTransfer.setData("text/plain", "");
  c.classList.add("dragging");
});
document.addEventListener("dragover", (e) => {
  const c = e.target.closest?.(".cell");
  if (!dragging || !c || c.dataset.ref === dragging.ref) return;
  e.preventDefault();
  for (const o of document.querySelectorAll(".cell.over")) if (o !== c) o.classList.remove("over");
  c.classList.add("over");
});
document.addEventListener("dragend", () => {
  dragging = null;
  for (const o of document.querySelectorAll(".cell.over, .cell.dragging")) o.classList.remove("over", "dragging");
});
document.addEventListener("drop", async (e) => {
  const c = e.target.closest?.(".cell");
  const d = dragging;
  dragging = null;
  if (!d || !c || c.dataset.ref === d.ref) return;
  e.preventDefault();
  const target = c.dataset.ref;
  if (d.ref.startsWith("d:") && target.startsWith("c:")) return arrange({ op: "into", device: d.ref.slice(2), collection: target.slice(2) });
  if (c.dataset.level !== d.level) return;
  const refs = levelRefs(d.level), from = refs.indexOf(d.ref), to = refs.indexOf(target);
  if (from < 0 || to < 0) return;
  await move(d.ref, from < to ? refs[to + 1] ?? null : target);
});
// The corner button: a right click, or a hold, picks how long to mute;
// it opens no tile menu.
let muteHold = null, muteHeld = false;
const cornerDevice = (e) => {
  const b = e.target.closest?.(".mute-corner");
  return b ? state.devices.find((x) => x.id === b.dataset.mute) : undefined;
};
document.addEventListener("contextmenu", (e) => {
  const d = cornerDevice(e);
  if (d === undefined) return;
  e.preventDefault();
  e.stopImmediatePropagation();
  clearTimeout(muteHold);
  if (!muteHeld && d && !shownMuted(d)) muteFor(d);
}, true);
document.addEventListener("pointerdown", (e) => {
  const d = cornerDevice(e);
  if (d === undefined) return;
  e.stopImmediatePropagation();
  muteHeld = false;
  if (!d || e.button !== 0 || shownMuted(d)) return;
  muteHold = setTimeout(() => { muteHeld = true; muteFor(d); }, 600);
}, true);
for (const ev of ["pointerup", "pointerleave", "pointercancel"]) document.addEventListener(ev, () => clearTimeout(muteHold), true);
document.addEventListener("contextmenu", (e) => {
  const c = e.target.closest?.(".cell");
  if (!c) return;
  e.preventDefault();
  clearTimeout(tileHold);
  if (!tileHeld) openMenu(c.dataset.ref, c.dataset.level);
});
// Holding a tile without moving opens its menu; moving first is a drag.
let tileHold = null, tileHeld = false, holdAt = null;
document.addEventListener("pointerdown", (e) => {
  const c = e.target.closest?.(".cell");
  tileHeld = false;
  if (!c || e.button !== 0) return;
  holdAt = [e.clientX, e.clientY];
  tileHold = setTimeout(() => { tileHeld = true; openMenu(c.dataset.ref, c.dataset.level); }, 600);
});
document.addEventListener("pointermove", (e) => {
  if (holdAt && Math.hypot(e.clientX - holdAt[0], e.clientY - holdAt[1]) > 6) clearTimeout(tileHold);
});
for (const ev of ["pointerup", "pointercancel", "dragstart"]) document.addEventListener(ev, () => { clearTimeout(tileHold); holdAt = null; });

// The orbits: up to six devices on the inner one, the rest on the outer,
// this computer at the centre.
export function spots(count, radii, cx, cy) {
  if (count === 0) return [];
  const rings = radii.length === 1 ? [[radii[0], count, 0]] : [[radii[0], 6, 0], [radii[1], count - 6, 0.5]];
  const out = [];
  for (const [r, n, turn] of rings) {
    for (let i = 0; i < n; i++) {
      const a = ((i + turn) / n) * 2 * Math.PI - Math.PI / 2;
      out.push([cx + r * Math.cos(a), cy + r * Math.sin(a)]);
    }
  }
  return out;
}

function renderOrbit(box, others) {
  const me = state.devices.find((d) => d.self);
  const w = box.clientWidth, h = box.clientHeight;
  const side = Math.min(w, h), cx = w / 2, cy = h / 2;
  const radii = others.length > 6 ? [side * 0.28, side * 0.43] : [side * 0.36];
  const at = spots(others.length, radii, cx, cy);
  const rings = radii.map((r) => `<circle cx="${cx}" cy="${cy}" r="${r}" fill="none" stroke="var(--line)"/>`).join("");
  const lines = others.map((d, i) => d.online
    ? `<line x1="${cx}" y1="${cy}" x2="${at[i][0]}" y2="${at[i][1]}" stroke="var(--accent)" stroke-opacity=".35" stroke-width="1.5" stroke-dasharray="4 6"/>` : "").join("");
  box.innerHTML = `<div class="orbit"><svg class="rings">${rings}${lines}</svg>` +
    (me ? `<button class="hub" data-id="${esc(me.id)}" style="left:${cx}px;top:${cy}px">${glyph(me, 40)}<span>${esc(t("This computer"))}</span></button>` : "") +
    others.map((d, i) => `<button class="node${d.id === selected ? " selected" : ""}" data-id="${esc(d.id)}" style="left:${at[i][0]}px;top:${at[i][1]}px">` +
      `${glyph(d, 48)}<span class="name">${esc(d.name)}</span></button>`).join("") + `</div>`;
}

// The details beside the devices, as the phones' summary, then what an
// admin computer may do with it.
function renderDetail() {
  const pane = $("detail");
  const d = state.devices.find((x) => x.id === selected);
  if (!d) {
    selected = null;
    pane.hidden = true;
    return;
  }
  pane.hidden = false;
  const kind = kindOf(d);
  // One line in sight; the rest under More.
  const keys = { file: "Keys in a file", rootless: "Keys in a file", hardware: "Keys in hardware", proven: "Keys in proven hardware" }[d.store];
  const summary = [systemWithVersion(d), d.version && "CBB " + d.version, keys && t(keys)].filter(Boolean).join(" · ");
  const lines = [[t("Type"), t(kinds[kind])]];
  if (d.mac) lines.push([t("MAC address"), d.mac, true]);
  else if (kind === "phone" || kind === "tablet") lines.push([t("MAC address"), t("hidden by the system")]);
  lines.push([t("Role"), t({ phone: "Phone app", watch: "Watch" }[d.role] ?? "Member")]);
  if (d.forward_only) lines.push([t("Copies"), t("Passes them on, reads none")]);
  if (d.hub) lines.push([t("Internet"), state.status?.away?.hub_device === d.id ? t("The group's hub, in use now") : t("The group's hub")]);
  if (d.muted) lines.push([t("Copies"), muteUntil(d.muted_until_ms)]);
  if (!d.online && d.last_seen_ms) lines.push([t("Last seen"), new Date(d.last_seen_ms).toLocaleString(lang)]);
  lines.push([t("Device ID"), d.id, true]);
  const badges = [d.self && t("This computer"), d.root && t("main device"), d.admin && !d.root && t("admin"), d.hub && t("hub"), d.frozen && t("frozen")].filter(Boolean);

  const me = state.devices.find((x) => x.self);
  const busy = state.busy ? "disabled" : "";
  // The house: this computer's own sync, or, on an admin, another
  // member's that is online; the phones refuse.
  const syncOn = d.self ? state.status?.mode !== "own" : d.mode !== "own";
  const mayTurn = d.self || (me?.admin && d.online && d.role === "member");
  const house = (d.self || d.mode) ? `<label class="switch row-switch"><span>${icon("house", 18)} ${esc(t("Sync"))}</span>` +
    `<input type="checkbox" data-sync-for="${esc(d.self ? "" : d.id)}" ${syncOn ? "checked" : ""} ${mayTurn && !state.busy ? "" : "disabled"}></label>` : "";
  // The row of icons: mute.
  const row = [];
  if (me?.admin) {
    if (d.muted) row.push(["unmute", t("Unmute")]);
    else if (d.online || d.self) row.push(["mute", t("Mute")]);
  }
  // The menu: rename, make it an admin, freeze, unfreeze, remove (this
  // computer leaves in Settings);
  // what the service says this computer may do to it (Device.actions), as
  // every app shows.
  const may = (a) => (d.actions || []).includes(a);
  const actions = [];
  if (may("rename")) actions.push(["rename", t("Rename")]);
  if (may("thaw")) actions.push(["unfreeze", t("Unfreeze")]);
  if (may("freeze")) actions.push(["freeze", t("Freeze"), true]);
  if (may("make_admin")) actions.push(["admin", t("Make it an admin")]);
  if (may("remove")) actions.push(["remove", t("Remove"), true]);
  pane.innerHTML = `<div class="detail-head">${glyph(d, 56)}<div><div class="name">${esc(d.name)} ${dot(d.online || d.self)}</div>` +
    `<div class="badges">${badges.map((b) => `<span class="badge">${esc(b)}</span>`).join("")}</div>` +
    `<div class="dim small">${esc(summary)}</div></div>` +
    `<button class="icon close" id="close" title="${esc(t("Close"))}" aria-label="${esc(t("Close"))}">${icon("close")}</button></div>` +
    (house ? `<div class="card">${house}</div>` : "") +
    (row.length ? `<div class="icon-actions">${row.map(([a, label]) => `<button class="glass" data-action="${a}" ${busy}>${esc(label)}</button>`).join("")}</div>` : "") +
    `<details class="card more-lines"><summary>${esc(t("More"))}</summary>` +
    lines.map(([k, v, mono]) => `<div class="line"><span class="dim">${esc(k)}</span><span class="value${mono ? " mono" : ""}">${esc(v)}</span></div>`).join("") + `</details>` +
    hubLine(d, me) +
    (state.waiting === d.id ? `<p class="dim small waiting">… ${esc(t("Waiting for %s to confirm…", d.name))}</p>` : "") +
    (actions.length
      ? `<div class="card actions">${actions.map(([a, label, danger]) => `<button data-action="${a}"${danger ? ' class="danger"' : ""} ${busy}>${esc(label)}</button>`).join("")}</div>` : "") +
    (me?.admin ? "" : `<p class="dim small">${esc(t("This computer is no admin of the group: the phone or an admin computer adds and removes devices."))}</p>`);
  // The More section stays open across the redraws while it is open.
  const more = pane.querySelector(".more-lines");
  more.open = moreOpen;
  more.addEventListener("toggle", () => { moreOpen = more.open; });
}
let moreOpen = false;

// ask shows the confirmation dialog; it resolves to the typed text for a
// field, true for a plain yes, or null.
function ask(title, text, ok, field) {
  return new Promise((resolve) => {
    const dlg = $("confirm");
    $("confirm-title").textContent = title;
    $("confirm-text").textContent = text;
    $("confirm-ok").textContent = ok;
    const input = $("confirm-input");
    input.hidden = field === undefined;
    input.value = field ?? "";
    // A close event comes later than the close itself: one left over from
    // the last question finds the dialog open again and is not this one's.
    dlg.onclose = () => { if (!dlg.open) resolve(dlg.returnValue === "ok" ? (field === undefined ? true : input.value) : null); };
    dlg.returnValue = "";
    dlg.showModal();
    if (field !== undefined) input.select();
  });
}

// closed resolves once the dialog has closed. A close event comes as a
// task of its own: one left over from the dialog's last close, which
// arrives after it opened again, finds it open and is not this one's.
function closed(dlg) {
  return new Promise((done) => {
    const on = () => {
      if (dlg.open) return;
      dlg.removeEventListener("close", on);
      done();
    };
    dlg.addEventListener("close", on);
  });
}

async function act(method, ...args) {
  state.busy = true;
  render();
  try {
    await call(method, ...args);
  } catch (e) {
    console.error(method, e);
  }
  await refresh();
}

// waitAct sends a change that the device d must confirm (hub, admin,
// freeze, name): its card says whom it waits for, and every button stays
// off until the answer (docs/apps.md, "Waiting for a device").
async function waitAct(d, method, ...args) {
  state.waiting = d.id;
  try {
    await act(method, ...args);
  } finally {
    state.waiting = null;
    render();
  }
}

// leave asks, then takes this computer out of its group (D-83). The main
// device of a group with other devices names them: it removes them all
// first, which the service does (cbb leave -force). While it leaves,
// "Leaving the group…" covers the window.
async function leave() {
  const me = state.devices.find((x) => x.self);
  const others = me?.root ? state.devices.filter((x) => !x.self).map((x) => x.name) : [];
  const yes = others.length
    ? await ask(t("Remove every device and leave?"), t("This device is the group's main device, so leaving removes every other device first: %s. Devices that are on and connected learn it now and stop syncing. Devices that are off keep the group until each one leaves it. Nothing undoes this.", others.join(", ")), t("Remove all and leave"))
    : await ask(t("Leave the group?"), t("This computer's keys and the group's files here are deleted, and remote paste and the quick actions are turned off; the rest of the settings stay. It can then join this group or another one. The group lists it until an admin removes it."), t("Leave"));
  if (!yes) return;
  selected = null;
  state.leavingNow = true;
  try {
    await act("Leave", others.length > 0);
  } finally {
    state.leavingNow = false;
    render();
  }
}

async function deviceAction(action) {
  const d = state.devices.find((x) => x.id === selected);
  if (!d) return;
  switch (action) {
    case "rename": {
      const name = await ask(t("Rename %s", d.name), t("Every device of the group shows the new name."), t("Rename"), d.name);
      if (name?.trim()) await waitAct(d, "Rename", d.id, name.trim());
      break;
    }
    case "remove":
      if (await ask(t("Remove %s?", d.name), t("It will no longer sync with your devices. To add it again, pair it again."), t("Remove"))) await act("Remove", d.id);
      break;
    case "leave":
      await leave();
      break;
    case "admin": {
      // A key in a file is never an admin's, so its device offers no such
      // action (D-151).
      const text = d.role === "phone"
        ? t("It can then add and remove devices. Its keys are in the phone's hardware, which never lets them out.")
        : t("It can then add and remove devices with cbb pair and cbb remove. Its keys are in its hardware, which never lets them out.");
      if (await ask(t("Make %s an admin?", d.name), text, t("Make it an admin"))) await waitAct(d, "MakeAdmin", d.id);
      break;
    }
    case "hub": {
      // This computer turns sync over the internet on with its hub, by its
      // user's word here; another one must have it on already.
      const awayOn = d.self && !state.status?.away;
      const text = awayOn
        ? t("A hub needs sync over the internet, which is off on this computer, so this turns it on first. Your devices that connect over the internet then reach the group through this computer, through the project's forwarder at cbb.tools.")
        : d.self
          ? t("Your devices that connect over the internet then reach the group through it, through the project's forwarder at cbb.tools.")
          : t("Your devices that connect over the internet then reach the group through it, through the project's forwarder at cbb.tools. Sync over the internet must be on there already; only its own user turns it on.");
      if (await ask(t("Make %s a hub?", d.name), text, t("Make it a hub"))) await waitAct(d, "MakeHub", d.self ? "" : d.id, awayOn, false);
      break;
    }
    case "hub-forward":
      if (await ask(t("Make %s a hub?", d.name), t("Your devices that connect over the internet then reach the group through it, through the project's forwarder at cbb.tools. Sync over the internet must be on there already; only its own user turns it on.") +
        " " + t("A hub that only passes the copies on cannot read them: they are sealed to your other devices only, so its keys need no hardware."), t("Make it a hub"))) await waitAct(d, "MakeHub", d.id, false, true);
      break;
    case "unhub": {
      const other = state.devices.some((x) => x.id !== d.id && x.hub);
      const text = other
        ? t("Your devices that connect over the internet then go through the group's next hub.")
        : t("The group has no other hub: your devices that connect over the internet stop syncing until a device is a hub again. To keep them syncing, make another computer a hub first.");
      if (await ask(t("Stop %s being the hub?", d.name), text, t("Stop being the hub"))) await waitAct(d, "StopHub", d.self ? "" : d.id);
      break;
    }
    case "mute": {
      const ms = await pickTime(t("Mute %s?", d.name), t("Its copies do not reach the group until then; it still takes the group's copies. Any admin unmutes it."), t("Until an admin unmutes it"));
      if (ms !== null) await act("Mute", d.id, ms);
      break;
    }
    case "unmute":
      await act("Unmute", d.id);
      break;
    case "freeze":
      if (await ask(t("Freeze %s?", d.name), t("For a stolen admin: it changes nothing more and the others refuse it until an admin unfreezes or removes it."), t("Freeze"))) await waitAct(d, "Freeze", d.id);
      break;
    case "unfreeze":
      if (await ask(t("Unfreeze %s?", d.name), t("Unfreeze it only if it is in safe hands; otherwise remove it."), t("Unfreeze"))) await waitAct(d, "Unfreeze", d.id);
      break;
  }
}

// saving holds the last save, so that quick changes reach the service one
// after another and the last choice is the one kept.
let saving = Promise.resolve();

function saveSettings(change) {
  state.settings = { ...state.settings, ...change };
  applyTheme();
  render();
  renderSettings();
  const s = state.settings;
  saving = saving.then(() => call("SaveSettings", s)).catch((e) => console.error("settings", e));
  return saving;
}

// A language by its own name, as the system knows it.
function languageName(l) {
  try {
    const n = new Intl.DisplayNames([l], { type: "language" }).of(l);
    return n ? n[0].toLocaleUpperCase(l) + n.slice(1) : l;
  } catch {
    return l;
  }
}

// The themes' names in Settings, as the phones have them.
const themeTitles = {
  board: "Chalkboard", blueprint: "Blueprint", precise: "Precise", glass: "Glass", soft: "Soft", swiss: "Swiss",
  hardware: "Hardware", deco: "Art Deco", liquid: "Liquid Glass", terminal: "Terminal", retro: "Retro",
};

function renderSettings() {
  const s = state.settings;
  const dark = s.appearance === "dark" || (s.appearance !== "light" && darkQuery.matches);
  const current = themes.some((th) => th.name === s.theme) ? s.theme : themes[0].name;
  $("swatches").innerHTML = themes.map((th) => {
    const p = dark ? th.dark : th.light;
    return `<button type="button" role="radio" data-theme="${th.name}" aria-checked="${th.name === current}" ` +
      `style="background:linear-gradient(135deg, ${p.background} 50%, ${p.accent} 50%)" ` +
      `title="${esc(t(themeTitles[th.name] ?? th.name))}" aria-label="${esc(t(themeTitles[th.name] ?? th.name))}"></button>`;
  }).join("");
  for (const b of document.querySelectorAll("[data-appearance]")) b.setAttribute("aria-checked", String(b.dataset.appearance === s.appearance));
  $("language").innerHTML = `<option value="">${esc(t("System language"))}</option>` +
    (state.languages ?? ["en"]).map((l) => `<option value="${l}" ${l === s.lang ? "selected" : ""}>${esc(languageName(l))}</option>`).join("");
  $("at-login").checked = state.at_login;
  $("advanced").checked = !!s.advanced;
  $("advanced-box").hidden = !s.advanced;
  $("advanced-recovery").hidden = !state.status?.group;
  // Leaving is here, as on the phones (D-83).
  const me = state.devices?.find((x) => x.self);
  $("leave-box").hidden = !state.status?.group || !!state.status?.removed;
  $("leave-footer").textContent = me?.root ? t("This device is the group's main device: leaving removes every other device first.")
    : t("Deletes this device's keys and the group's files here; the settings stay.");
  $("settings-leave").disabled = state.busy;
  // The service's switches for this computer, which it confirms with the
  // user at each change.
  const paste = state.status?.paste;
  $("computer-box").hidden = !paste;
  $("paste-on").checked = !!paste?.on;
  $("paste-enter").checked = !!paste?.enter;
  $("paste-enter-row").hidden = !paste?.on;
  $("hub-allow").checked = !!state.status?.hub_allow;
  for (const id of ["paste-on", "paste-enter", "hub-allow"]) $(id).disabled = state.busy;
  $("servers-box").innerHTML = serversBox();
  renderGroupSettings();
  $("details").checked = s.details ?? state.show_details;
  // Seven taps on the version show the switch, as on the phones; it stays
  // in sight once it is on.
  $("details-row").hidden = versionTaps < 7 && !s.details;
  $("version").textContent = state.version;
}
let versionTaps = 0;

// The group's settings, as the phones have them (docs/apps.md, Settings):
// how long a copy and a secret live (D-129), on the root and the admins,
// and whether the group requires attestation of its main device's and
// admins' keys, on the root (D-151). Each choice signs a record.
export const ttlChoices = [60000, 300000, 900000, 1800000, 3600000];
export const secretTtlChoices = [5000, 15000, 30000, 60000];
export function lifetime(ms) {
  const s = Math.round(ms / 1000);
  return s >= 60 && s % 60 === 0 ? t("%d min", s / 60) : t("%d s", s);
}
// The choices, with the group's own when it is none of them.
function lifetimeOptions(choices, current) {
  const all = choices.includes(current) || !current ? choices : [...choices, current].sort((a, b) => a - b);
  return all.map((ms) => `<option value="${ms}" ${ms === current ? "selected" : ""}>${esc(lifetime(ms))}</option>`).join("");
}
function renderGroupSettings() {
  const me = state.devices?.find((x) => x.self);
  const s = state.status ?? {};
  $("group-box").hidden = !s.group || !me?.admin;
  if ($("group-box").hidden) return;
  $("ttl").innerHTML = lifetimeOptions(ttlChoices, s.ttl_ms || 300000);
  $("secret-ttl").innerHTML = lifetimeOptions(secretTtlChoices, s.secret_ttl_ms || 60000);
  $("key-level-row").hidden = !me.root;
  $("require-attestation").checked = s.key_level === "proven";
}
async function setKeyLevel(level) {
  await act("SetKeyLevel", level);
  renderGroupSettings();
}

function openSettings() {
  renderSettings();
  $("settings-dialog").showModal();
}

// Why this computer does not sync (docs/apps.md, "Why it does not sync"):
// the service's status carries the core's reasons, the one that stops the
// most first; the tray only says each code in its words.
function whyTitle(r) {
  const names = (r.devices ?? []).join(", ");
  const date = r.until_ms ? new Date(r.until_ms).toLocaleString(lang, { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" }) : "";
  switch (r.code) {
    case "not_in_group": return t("This device is in no group.");
    case "removed": return t("This device was removed from the group.");
    case "frozen": return t("This device's rights as a trusted device are paused.");
    case "stopped": return t("The group's records stop the exchange.");
    case "secrets_stopped": return t("The group sends no secrets until its owner decides.");
    case "sync_off": return r.until_ms ? t("Sync is off on this device until %s.", date) : t("Sync is off on this device.");
    case "only_device": return t("This is the group's only device.");
    case "away_off": return t("No device of the group is on this network.");
    case "new_network": return t("This computer has not met its group on this network.");
    case "no_hub": return t("Internet is on, but the group has no hub.");
    case "hub_not_met": return t("Internet is on, but this device has not been on the hub's local network yet.");
    case "tunnel_blocked": return t("The tunnel to the hub %s does not get through.", r.device);
    case "hub_unreachable": return t("The hub %s does not answer.", r.device);
    case "alone": return t("Connected, but no other device of the group is online.");
    case "relay_down": return t("The relay does not answer.");
    case "hub_waiting": return t("This device is the hub, and no device has connected yet.");
    case "muted": return r.until_ms ? t("This device is muted until %s: its copies do not reach the group.", date) : t("This device is muted: its copies do not reach the group.");
    case "forwarder_down": return t("The forwarder does not take this hub.");
    case "entries_stale": return t("The list of the forwarders' entry points is out of date.");
    case "newer": return t("The group has records of a newer version.");
    case "unreached": return t("Devices on the local network cannot connect to this one: %s.", names);
    case "devices_offline": return t("Offline: %s.", names);
    case "devices_sync_off": return t("Sync is off on: %s.", names);
    case "devices_muted": return t("Muted: %s.", names);
    case "update": return t("CBB %s is available.", r.value);
    case "admins_conflict": return t("Two admins disagree about a device: the group waits for its main device.");
    case "admits_conflict": return t("Blocked until the main device decides: %s. Two admins admitted them differently.", names);
    case "root_two_histories": return t("The main device's key signed two different histories, so the group stopped.");
    case "recovery_fork": return t("The group's recovery key was used twice, so the group stopped for good.");
    case "change_arriving": return t("A change of the group's main device is on its way.");
    case "checkpoint_stuck": return t("The main device's records wait for records no device has passed on.");
    case "owner_disagrees": return t("This device and the group disagree about which device is the main one.");
    case "no_secrets_here": return t("The group sends no secrets to this device.");
    case "nothing_here": return t("The group sends nothing to this device.");
    case "copy_waits": return t("A copy waits until this device learns which device sent it.");
    default: return r.code;
  }
}

function whyAction(r) {
  switch (r.code) {
    case "not_in_group": return t("Start a group or join one.");
    case "removed": return t("Leave the group on this device, then join again.");
    case "frozen": return t("Ask the group's owner to restore its rights.");
    case "stopped": return t("The group's owner decides on its alerts.");
    case "sync_off": return t("Turn sync on.");
    case "only_device": return t("Add a phone or a computer.");
    case "away_off": return t("Turn on Internet.");
    case "new_network": return t("If you trust this network, mark it as trusted.");
    case "no_hub": return t("Make one of your computers the hub, on its page in the app.");
    case "hub_not_met": return t("Connect it once to the hub's local network while the hub is on: then it reaches the hub from anywhere.");
    case "tunnel_blocked": return t("This network may block tunnels: turn on Strict networks on the hub.");
    case "hub_unreachable": return t("Check that the hub is on and online.");
    case "alone": return t("Turn on another device of the group.");
    case "relay_down": return t("Check the internet connection; CBB tries again by itself.");
    case "hub_waiting": return t("Devices reach it over the internet after they connect once to its local network with Internet on.");
    case "muted": return t("Unmute it from a trusted device of the group.");
    case "forwarder_down": return t("Devices that connect over the internet may not reach it; CBB tries again by itself.");
    case "entries_stale": return t("Update CBB on a computer of the group.");
    case "admins_conflict": return t("On the group's main device, decide in its alerts.");
    case "admits_conflict": return t("On the main device, admit the device yourself, remove it, or remove one of the two admins.");
    case "root_two_histories": return t("Move the group to a new main device with the group's recovery key.");
    case "recovery_fork": return t("Make a new group and join your devices to it.");
    case "change_arriving": return t("Keep this device on near the group's other devices until it arrives.");
    case "checkpoint_stuck": return t("Turn on the group's other devices.");
    case "owner_disagrees": return t("Leave the group on this device, then join again.");
    case "no_secrets_here": return t("Ask the group's owner to let it have secrets.");
    case "nothing_here": return t("Ask the group's owner to restore its rights.");
    case "newer": return t("Update CBB on this device.");
    case "unreached": return t("Let CBB through this computer's firewall.");
    default: return "";
  }
}

function renderWhy() {
  const why = state.status?.why ?? [];
  const row = (r, main) => {
    const action = whyAction(r);
    const detail = (state.settings?.details ?? state.show_details) ? [r.code, r.detail].filter(Boolean).join(": ") : "";
    // A network where the group is, which this computer has not met it
    // on, the user names as home here, as cbb network does.
    const fix = r.code === "new_network" ? `<button data-local-network ${state.busy ? "disabled" : ""}>${esc(t("Trust this network"))}</button>` : "";
    return `<div class="why ${esc(r.level)}${main ? " main" : ""}" data-code="${esc(r.code)}"><div>${esc(whyTitle(r))}</div>` +
      (action ? `<div class="dim small">${esc(action)}</div>` : "") + fix +
      (detail ? `<div class="dim small mono">${esc(detail)}</div>` : "") + `</div>`;
  };
  $("why-list").innerHTML = !state.status ? "" : why.length === 0
    ? `<p>${esc(t("Everything syncs."))}</p>`
    : row(why[0], true) + (why.length > 1 ? `<h3>${esc(t("Also"))}</h3>` + why.slice(1).map((r) => row(r, false)).join("") : "");
}

// The add dialog: on the root or an admin it opens a pairing window
// (cbb pair -app as the administrator, admit.go) and shows its six digits,
// which a new computer types, and its QR code, which a new phone scans
// (D-119). Closing the dialog closes the window. The device joins as a
// plain member (D-148).
let windowSeq = 0, windowRun = null;

function openAdd() {
  const me = state.devices.find((x) => x.self);
  $("admit-box").hidden = !me?.admin;
  $("admit-none").hidden = !!me?.admin;
  $("invite").hidden = !me?.admin;
  const dlg = $("add-dialog");
  // A close event comes as a task of its own: one that arrives after the
  // dialog opened again belongs to the window before and must not end this one.
  dlg.onclose = () => {
    if (!dlg.open) closeWindow();
  };
  dlg.showModal();
  if (me?.admin) openWindow();
}

async function closeWindow() {
  windowSeq++;
  if (!windowRun) return;
  await call("CloseWindow").catch((e) => console.error("CloseWindow", e));
  await windowRun;
}

async function openWindow() {
  await closeWindow();
  const id = ++windowSeq;
  $("admit-wait").hidden = false;
  $("admit-window").hidden = true;
  $("admit-refused").hidden = true;
  let running = true;
  const ended = call("OpenWindow").catch((e) => console.error("OpenWindow", e)).finally(() => { running = false; });
  windowRun = ended;
  const dlg = $("add-dialog");
  while (running && dlg.open && id === windowSeq) {
    let w;
    try {
      w = await call("WindowState");
    } catch (e) {
      console.error("WindowState", e);
    }
    if (w?.code && id === windowSeq) {
      $("admit-wait").hidden = true;
      $("admit-window").hidden = false;
      $("admit-qr").hidden = !w.image;
      if (w.image) $("admit-qr").src = w.image;
      $("admit-digits").textContent = w.code;
      const min = Math.max(0, Math.ceil((w.ends - Date.now()) / 60000));
      $("admit-ends").textContent = t("The code is valid for %d more min.", min);
      $("admit-refused").hidden = !w.refused;
      $("admit-refused").textContent = w.refused ? t("A device did not pair: %s", w.refused) : "";
    }
    await new Promise((r) => setTimeout(r, w?.code ? 1000 : 300));
  }
  await ended;
  if (windowRun === ended) windowRun = null;
  if (id === windowSeq && dlg.open) dlg.close("done");
  await refresh();
}

// A remote invitation for a device far away (docs/protocol.md, section
// 12): Invite runs until it ends, while the dialog asks InviteState for its
// QR code and the device that asks to join, which the user admits only if
// it shows the same fingerprint (invite.go). Closing the dialog cancels.
let inviting = false;

async function invite() {
  $("add-dialog").close();
  if (inviting) return;
  inviting = true;
  const dlg = $("invite-dialog");
  $("invite-wait").hidden = false;
  $("invite-code").hidden = true;
  $("invite-ask").hidden = true;
  let running = true;
  const ended = call("Invite").catch((e) => console.error("Invite", e)).finally(() => {
    running = false;
    if (dlg.open) dlg.close("done");
  });
  dlg.onclose = () => {
    if (running && !dlg.open) call("CancelInvite").catch((e) => console.error("CancelInvite", e));
  };
  $("invite-yes").onclick = () => call("AnswerInvite", true).catch((e) => console.error("AnswerInvite", e));
  $("invite-no").onclick = () => call("AnswerInvite", false).catch((e) => console.error("AnswerInvite", e));
  dlg.returnValue = "";
  dlg.showModal();
  while (running && dlg.open) {
    let i;
    try {
      i = await call("InviteState");
    } catch (e) {
      console.error("InviteState", e);
    }
    if (i?.image) {
      $("invite-wait").hidden = true;
      $("invite-code").hidden = !!i.joining;
      $("invite-qr").src = i.image;
      $("invite-text").textContent = i.text;
      $("invite-ends").textContent = t("The invitation is valid until %s.", new Date(i.ends).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" }));
      $("invite-ask").hidden = !i.joining;
      if (i.joining) {
        $("invite-ask-title").textContent = t("%s (%s) used the invitation. Admit it only if the device shows the same fingerprint:", i.joining.name, i.joining.os);
        $("invite-fingerprint").textContent = i.joining.fingerprint;
      }
    }
    await new Promise((r) => setTimeout(r, 500));
  }
  await ended;
  inviting = false;
  await refresh();
}

// The recovery key moves the group to this computer, for example when the
// phone that was its main device is lost; this computer must be in the
// group.
async function recovery() {
  if (!state.status?.group) {
    await ask(t("Move the group to this computer"), t("With the group's recovery key, this computer becomes the main device, for example when the old one is lost. Join the group first, then move it here in Settings."), t("OK"));
    return;
  }
  // Who stays: the core's list of the group's devices, each ticked but the
  // old main device; an unticked one leaves the group in the same act. The
  // key comes from the sheet, or a YubiKey that holds it opens with its PIN.
  const dlg = $("recover-dialog");
  const others = (state.devices ?? []).filter((d) => !d.self);
  $("recover-who").innerHTML = others.map((d) =>
    `<label class="switch"><input type="checkbox" data-stays="${esc(d.id)}" ${d.root ? "" : "checked"}> <span>${esc(d.name || d.id)}</span></label>`).join("");
  $("recover-key").placeholder = t("The recovery key's text, as on the sheet");
  $("recover-pin").placeholder = t("The YubiKey's PIN");
  $("recover-key").value = $("recover-pin").value = "";
  $("recover-card").checked = false;
  const sync = () => {
    const card = $("recover-card").checked;
    $("recover-key").hidden = card;
    $("recover-pin").hidden = !card;
    $("recover-ok").disabled = !(card ? $("recover-pin").value : $("recover-key").value.trim());
  };
  $("recover-card").onchange = $("recover-key").oninput = $("recover-pin").oninput = sync;
  sync();
  dlg.returnValue = "";
  dlg.showModal();
  await closed(dlg);
  if (dlg.returnValue !== "ok") return;
  const leave = [...dlg.querySelectorAll("[data-stays]")].filter((c) => !c.checked).map((c) => c.dataset.stays);
  const card = $("recover-card").checked;
  const secret = card ? $("recover-pin").value : $("recover-key").value.trim();
  $("recover-key").value = $("recover-pin").value = "";
  if (secret) await act("Recover", secret, leave, card);
}

// Before joining, what this computer allows once it joins (D-152): a
// notice, not a list of consents, until Don't show again is ticked. It
// resolves whether to go on.
async function joinNotice() {
  if (state.settings?.join_notice_hidden) return true;
  const dlg = $("join-notice");
  $("join-notice-hide").checked = false;
  const answer = await new Promise((resolve) => {
    dlg.onclose = () => { if (!dlg.open) resolve(dlg.returnValue); };
    dlg.returnValue = "";
    dlg.showModal();
  });
  if (answer !== "ok") return false;
  if ($("join-notice-hide").checked) await saveSettings({ join_notice_hidden: true });
  return true;
}

// Joining a group (D-154): this computer shows its own code, which a
// phone of the group scans with Add a device (JoinOwnCode, cbb pair -app
// as the administrator, join.go); or the six digits or the link of a
// pairing window open on another computer, which cbb pair -code takes
// (JoinGroup) once the code is given up.
let joinTail = Promise.resolve();
async function joinGroup() {
  // A join given up a moment ago is still ending: this one waits for it.
  await joinTail;
  if (!(await joinNotice())) return;
  const dlg = $("join-dialog");
  const field = $("join-digits");
  field.value = "";
  field.placeholder = t("Six digits or the window's link");
  $("join-wait").hidden = false;
  $("join-code").hidden = true;
  const sync = () => {
    const v = field.value.trim();
    $("join-ok").disabled = !(/^\d{3}\s?\d{3}$/.test(v) || v.startsWith("cbb://pair?"));
  };
  field.oninput = sync;
  sync();
  let running = true;
  const ended = act("JoinOwnCode").finally(() => {
    running = false;
    if (dlg.open) dlg.close("done");
  });
  joinTail = ended;
  // Closed by the person: the code is given up at once, before the
  // digits, if any, go to cbb pair -code.
  let shut;
  const shutting = new Promise((r) => { shut = r; });
  dlg.onclose = () => {
    if (dlg.open) return;
    shut();
    if (running) call("CancelOwnCode").catch((e) => console.error("CancelOwnCode", e));
  };
  dlg.returnValue = "";
  dlg.showModal();
  while (running && dlg.open) {
    let o;
    try {
      o = await call("OwnCodeState");
    } catch (e) {
      console.error("OwnCodeState", e);
    }
    if (o?.image) {
      $("join-wait").hidden = true;
      $("join-code").hidden = false;
      $("join-qr").src = o.image;
      $("join-text").textContent = o.text;
    }
    await Promise.race([ended, shutting, new Promise((r) => setTimeout(r, 500))]);
  }
  const typed = dlg.returnValue === "ok" ? field.value.trim() : "";
  field.value = "";
  await ended;
  if (typed) await act("JoinGroup", typed);
}

// Joining a group far away with an invitation (join.go): its text, which
// cbb pair -invite takes as the administrator, then this computer's key
// fingerprint, which whoever invited it compares, until the join ends.
let joiningByInvite = false;
async function joinInvite() {
  if (joiningByInvite) return;
  if (!(await joinNotice())) return;
  const dlg = $("join-invite-dialog");
  const text = $("join-invite-text");
  text.value = "";
  $("join-invite-paste").hidden = false;
  $("join-invite-wait").hidden = $("join-invite-shown").hidden = true;
  $("join-invite-ok").hidden = false;
  const sync = () => { $("join-invite-ok").disabled = !text.value.trim().startsWith("cbb://join#"); };
  text.oninput = sync;
  sync();
  dlg.onclose = null;
  dlg.returnValue = "";
  dlg.showModal();
  await closed(dlg);
  if (dlg.returnValue !== "ok") return;
  const invitation = text.value.trim();
  text.value = "";
  joiningByInvite = true;
  $("join-invite-paste").hidden = $("join-invite-ok").hidden = true;
  $("join-invite-wait").hidden = false;
  let running = true;
  const ended = act("JoinInvite", invitation).finally(() => {
    running = joiningByInvite = false;
    if (dlg.open) dlg.close("done");
  });
  dlg.onclose = () => {
    if (running && !dlg.open) call("CancelJoin").catch((e) => console.error("CancelJoin", e));
  };
  dlg.returnValue = "";
  dlg.showModal();
  while (running && dlg.open) {
    let j;
    try {
      j = await call("JoinState");
    } catch (e) {
      console.error("JoinState", e);
    }
    if (j?.fingerprint) {
      $("join-invite-wait").hidden = true;
      $("join-invite-shown").hidden = false;
      $("join-invite-fingerprint").textContent = j.fingerprint;
    }
    await new Promise((r) => setTimeout(r, 500));
  }
  await ended;
}

async function refresh() {
  try {
    state = await call("State");
  } catch (e) {
    console.error("state", e);
    return;
  }
  await loadLanguage(state.lang);
  applyTheme();
  render();
  // What the tray asked for: the settings, or sync over the internet.
  let asked = "";
  try {
    asked = await call("TakeAsk");
  } catch (e) {
    console.error("TakeAsk", e);
  }
  if (asked === "settings" && !document.querySelector("dialog[open]")) openSettings();
  if (asked === "away") await turnAway();
  if (state.status?.bug && !askingBug && !document.querySelector("dialog[open]")) await askBug();
}

// askBug asks about the bug report of the service's panic before its last
// restart (docs/core-api.md, "Bug reports"): Allow or Cancel, "Always
// allow" after the second time, and "Technical details".
let askingBug = false;
async function askBug() {
  askingBug = true;
  try {
    const o = await call("Bug");
    if (!o) return;
    const dlg = $("bug-dialog");
    $("bug-report").textContent = o.report;
    $("bug-fixed").hidden = !o.fixed_in;
    $("bug-fixed").textContent = o.fixed_in ? t("Version %s fixes this: update CBB.", o.fixed_in) : "";
    $("bug-always-row").hidden = !o.offer_always;
    $("bug-always").checked = false;
    const answer = await new Promise((resolve) => {
      dlg.onclose = () => { if (!dlg.open) resolve(dlg.returnValue); };
      dlg.returnValue = "";
      dlg.showModal();
    });
    if (answer === "allow") await call("BugAllow", $("bug-always").checked);
    else await call("BugCancel");
  } catch (e) {
    console.error("bug", e);
  } finally {
    askingBug = false;
  }
}

document.addEventListener("click", async (e) => {
  const el = e.target.closest("button, input");
  if (!el || !state) return;
  if (el.dataset.layout) return saveSettings({ layout: el.dataset.layout });
  if (el.dataset.theme) return saveSettings({ theme: el.dataset.theme });
  if (el.dataset.appearance) return saveSettings({ appearance: el.dataset.appearance });
  if (el.dataset.mute !== undefined) {
    e.stopPropagation();
    if (muteHeld) { muteHeld = false; return; }
    const d = state.devices.find((x) => x.id === el.dataset.mute);
    if (d) return setMute(d, !shownMuted(d), 0);
    return;
  }
  if (el.dataset.server) return server(el.dataset.server);
  if (el.dataset.action) return deviceAction(el.dataset.action);
  if (el.dataset.menu) return openMenu(el.dataset.menu, el.dataset.level);
  if (el.dataset.filter) {
    filter = filter === el.dataset.filter ? null : el.dataset.filter;
    return render();
  }
  // A tap that held the tile opened its menu, and opens nothing more.
  if (tileHeld && el.closest(".cell")) {
    tileHeld = false;
    return;
  }
  if (el.dataset.open) {
    opened = el.dataset.open;
    return render();
  }
  if (el.dataset.syncFor !== undefined) {
    e.preventDefault();
    const on = !(el.dataset.syncFor ? state.devices.find((d) => d.id === el.dataset.syncFor)?.mode !== "own" : state.status?.mode !== "own");
    return act("SetSync", el.dataset.syncFor, on, 0);
  }
  if (el.dataset.localNetwork !== undefined) return act("HomeNetwork");
  if (el.dataset.strict) {
    // The box stays as it was until the change is saved and the status
    // says so.
    e.preventDefault();
    const cur = hubTunnel(state.status?.away);
    const to = tunnelAfter(el.dataset.strict, el.dataset.strict === "web" ? cur !== "vless" : cur === "plain");
    if (to === cur) return;
    const text = to === "vless"
      ? t("Your devices then try AmneziaWG first and, where UDP does not pass, reach this hub over VLESS to its forwarder, which must take VLESS. They get the new settings the next time they are on this hub's local network; until then they do not reach it over the internet.")
      : t("Your devices get the new settings the next time they are on this hub's local network; until then they do not reach it over the internet.");
    if (await ask(t("Change how the hub's tunnel hides?"), text, t("Change"))) await act("SetHub", to, "", "");
    return;
  }
  if (el.dataset.id) {
    selected = el.dataset.id;
    return render();
  }
  switch (el.id) {
    case "close": selected = null; return render();
    case "collection-back": opened = null; return render();
    case "update": return act("Update");
    case "add": return openAdd();
    case "invite": return invite();
    case "create": return act("CreateGroup");
    case "join": return joinGroup();
    case "join-invite": return joinInvite();
    case "recovery": case "advanced-recovery": $("settings-dialog").close(); return recovery();
    case "advanced-why":
      $("settings-dialog").close();
      renderWhy();
      return $("why-dialog").showModal();
    case "advanced-away": {
      // The hub and its tunnel are on this computer's card.
      $("settings-dialog").close();
      selected = state.devices.find((d) => d.self)?.id ?? null;
      return render();
    }
    case "version":
      versionTaps++;
      return renderSettings();
    case "leave": return leave();
    case "settings-leave": $("settings-dialog").close(); return leave();
    case "settings": return openSettings();
  }
});

// turnAway asks first, as cbb does, then turns sync over the internet on.
async function turnAway() {
  if (state.status?.away || state.status?.mode === "own") return;
  if (!(await ask(t("Turn Internet on?"),
    t("This computer then reaches the group's hub from the internet through the group's own WireGuard tunnel, the clipboard encrypted end to end. Its keys are files: encrypt the disk, keep the service's folder out of unencrypted backups, and remove the computer at once if it is lost."),
    t("Turn on")))) return;
  await act("SetAway", true);
}

$("away").addEventListener("click", async (e) => {
  e.stopPropagation();
  if (state.status?.away) return act("SetAway", false);
  await turnAway();
});

$("details").addEventListener("change", (e) => saveSettings({ details: e.target.checked }));
$("language").addEventListener("change", (e) => saveSettings({ lang: e.target.value }).then(refresh));
$("at-login").addEventListener("change", async (e) => {
  try {
    await call("SetAtLogin", e.target.checked);
  } catch (err) {
    console.error("SetAtLogin", err);
  }
  await refresh();
  renderSettings();
});
$("advanced").addEventListener("change", (e) => saveSettings({ advanced: e.target.checked }));
$("paste-on").addEventListener("change", (e) => act("SetPaste", e.target.checked, !!state.status?.paste?.enter, !!state.status?.paste?.console).then(renderSettings));
$("paste-enter").addEventListener("change", (e) => act("SetPaste", true, e.target.checked, !!state.status?.paste?.console).then(renderSettings));
$("hub-allow").addEventListener("change", (e) => act("SetHubAllow", e.target.checked).then(renderSettings));
$("ttl").addEventListener("change", (e) => act("SetTTL", Number(e.target.value), 0).then(renderGroupSettings));
$("secret-ttl").addEventListener("change", (e) => act("SetTTL", 0, Number(e.target.value)).then(renderGroupSettings));
$("require-attestation").addEventListener("change", (e) => setKeyLevel(e.target.checked ? "proven" : "hardware"));

// The house: a tap turns sync off until turned on again, or on; holding it
// (or its context menu) picks a time first.
let holdTimer = null, held = false;
async function pauseFor() {
  const ms = await pickTime(t("Turn sync off?"), t("The clipboard is then this computer's own."), t("Until I turn it on"));
  if (ms !== null) await act("SetSync", "", false, ms);
}
$("sync").addEventListener("pointerdown", () => {
  held = false;
  holdTimer = setTimeout(() => { held = true; pauseFor(); }, 600);
});
for (const ev of ["pointerup", "pointerleave", "pointercancel"]) $("sync").addEventListener(ev, () => clearTimeout(holdTimer));
// The context menu brings no click after it; a touch's hold may bring
// both, and the time is asked for once.
$("sync").addEventListener("contextmenu", (e) => {
  e.preventDefault();
  clearTimeout(holdTimer);
  if (!held) pauseFor();
});
$("sync").addEventListener("click", (e) => {
  e.stopPropagation();
  if (held) { held = false; return; }
  act("SetSync", "", state.status?.mode === "own", 0);
});
document.addEventListener("keydown", (e) => {
  if (document.querySelector("dialog[open]")) return;
  // Alt and the arrow keys move the focused tile in Arrange mode; Home and
  // End with Alt to the start and the end.
  const c = document.activeElement?.closest?.(".cell");
  if (c && e.altKey) {
    const steps = { ArrowLeft: -1, ArrowUp: -1, ArrowRight: 1, ArrowDown: 1, Home: -Infinity, End: Infinity }[e.key];
    if (steps !== undefined) {
      e.preventDefault();
      const ref = c.dataset.ref;
      Promise.resolve(moveBy(ref, c.dataset.level, steps)).then(() => document.querySelector(`.cell[data-ref="${CSS.escape(ref)}"] button`)?.focus());
      return;
    }
  }
  if (e.key === "Escape" && selected) {
    selected = null;
    render();
  } else if (e.key === "Escape" && opened) {
    opened = null;
    render();
  }
});
document.addEventListener("input", (e) => {
  if (e.target.id !== "search") return;
  query = e.target.value;
  render();
});
addEventListener("resize", () => state && state.settings.layout === "orbit" && render());

refresh();
// Not while a dialog is open or a tile is being dragged, which a redraw would drop.
setInterval(() => !document.querySelector("dialog[open]") && !dragging && refresh(), 4000);
