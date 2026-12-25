// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"bufio"
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net"
	"net/http"
	"net/http/httptest"
	"os"
	"os/exec"
	"path/filepath"
	"reflect"
	"regexp"
	"runtime"
	"slices"
	"strconv"
	"strings"
	"sync"
	"sync/atomic"
	"testing"
	"time"

	"github.com/coder/websocket"

	"github.com/HunterEwok/cbb/internal/control"
)

// The window's tests run frontend/ in a headless Chrome or Edge, as
// WebView2 runs it on Windows, against the real Desk: a stand-in for
// Wails' runtime passes each call to Desk's method over HTTP, a stand-in
// service answers on the control socket, and adminRun records what would
// run as the administrator. The browser is driven over the DevTools
// protocol. Without a browser the test is skipped, except in CI, where it
// fails.

// winRuntime is the stand-in for /wails/runtime.js.
const winRuntime = `export const Call = {
  ByName: async (name, ...args) => {
    window.$pending++;
    try {
      const r = await fetch("/call/" + name, { method: "POST", body: JSON.stringify(args) });
      const text = await r.text();
      if (!r.ok) throw new Error(text);
      return text ? JSON.parse(text) : null;
    } finally {
      // The caller goes on before the waiters look.
      window.$pending--;
      setTimeout(window.$wake);
    }
  },
};
`

func TestWindow(t *testing.T) {
	exe := findBrowser(t)
	svc := newFakeService(t)
	w := &window{t: t, svc: svc}
	dir, err := os.MkdirTemp("", "cbbui-desk")
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { os.RemoveAll(dir) })
	w.dir = dir
	srv := httptest.NewServer(w.handler())
	t.Cleanup(srv.Close)
	w.page = startBrowser(t, exe)
	w.page.call(t, "Page.enable", nil, nil)
	w.page.call(t, "Page.addScriptToEvaluateOnNewDocument", map[string]any{"source": pageWatch}, nil)
	w.cov = startJSCoverage(t, w.page)
	w.url = srv.URL + "/index.html"
	// What a subtest does not put in adminRun's place stands in too: the
	// add dialog begins to add a device as soon as it opens.
	oldRun := adminRun
	adminRun = func(a []string, in string, details bool) error { return w.fakeDangerousRun(a, in, details) }
	t.Cleanup(func() { adminRun = oldRun })

	t.Run("themes", w.themes)
	t.Run("collections", w.collections)
	t.Run("languages", w.languages)
	t.Run("contrast", w.contrast)
	t.Run("large text", w.largeText)
	t.Run("keyboard", w.keyboard)
	t.Run("screenshots", w.screenshots)
	t.Run("errors", w.errors)
	t.Run("admin", w.admin)
	t.Run("switches", w.switches)
	t.Run("add", w.add)
	t.Run("new group", w.newGroup)
	t.Run("join", w.joinGroup)
	t.Run("notices", w.notices)
	t.Run("an admin", w.anAdmin)
	t.Run("why", w.why)
	t.Run("invite", w.invite)
	t.Run("dangerous screens", w.dangerous)
}

// window is the page under test and what stands around it.
type window struct {
	t    *testing.T
	svc  *fakeService
	page *cdpPage
	cov  *jsCoverage
	url  string
	desk atomic.Pointer[Desk]
	// dir holds each Desk's desktop.json. It is not a subtest's TempDir:
	// a Desk may still be saving its settings when the subtest ends,
	// which Windows refuses to remove under it.
	dir   string
	desks atomic.Int32
	// ran lists what adminRun was asked to run; fail is its next answer.
	mu   sync.Mutex
	ran  [][]string
	fail error
}

func (w *window) handler() http.Handler {
	mux := http.NewServeMux()
	mux.HandleFunc("/wails/runtime.js", func(rw http.ResponseWriter, _ *http.Request) {
		rw.Header().Set("Content-Type", "text/javascript")
		io.WriteString(rw, winRuntime)
	})
	mux.HandleFunc("/call/", func(rw http.ResponseWriter, r *http.Request) {
		name := strings.TrimPrefix(r.URL.Path, "/call/main.Desk.")
		out, err := callDesk(w.desk.Load(), name, r.Body)
		if err != nil {
			http.Error(rw, err.Error(), http.StatusInternalServerError)
			return
		}
		rw.Header().Set("Content-Type", "application/json")
		rw.Write(out)
	})
	mux.Handle("/", http.FileServer(http.Dir("frontend")))
	return mux
}

// callDesk calls Desk's method by name with the JSON arguments, as Wails'
// binding does, and returns its first result as JSON.
func callDesk(d *Desk, name string, body io.Reader) ([]byte, error) {
	m := reflect.ValueOf(d).MethodByName(name)
	if !m.IsValid() {
		return nil, fmt.Errorf("Desk has no method %s", name)
	}
	var raw []json.RawMessage
	if err := json.NewDecoder(body).Decode(&raw); err != nil {
		return nil, err
	}
	if len(raw) != m.Type().NumIn() {
		return nil, fmt.Errorf("%s takes %d arguments, not %d", name, m.Type().NumIn(), len(raw))
	}
	args := make([]reflect.Value, len(raw))
	for i, a := range raw {
		v := reflect.New(m.Type().In(i))
		if err := json.Unmarshal(a, v.Interface()); err != nil {
			return nil, fmt.Errorf("%s argument %d: %w", name, i, err)
		}
		args[i] = v.Elem()
	}
	var result any
	for _, o := range m.Call(args) {
		if e, ok := o.Interface().(error); ok || o.Type() == reflect.TypeFor[error]() {
			if e != nil {
				return nil, e
			}
			continue
		}
		result = o.Interface()
	}
	return json.Marshal(result)
}

// open loads the window over a new Desk in lang and waits for its first
// picture.
func (w *window) open(lang string) *Desk {
	d := &Desk{socket: w.svc.path, lang: lang, tr: translations(lang),
		settings:     Settings{Appearance: "system", Layout: "tiles"},
		settingsPath: filepath.Join(w.dir, fmt.Sprintf("desktop-%d.json", w.desks.Add(1)))}
	w.desk.Store(d)
	// Each window starts from the group's order, as a fresh member would.
	w.svc.mu.Lock()
	w.svc.arrangement = Arrangement{}
	w.svc.mu.Unlock()
	w.cov.take(w.t, w.page)
	w.page.call(w.t, "Page.navigate", map[string]any{"url": w.url}, nil)
	w.wait(`document.readyState === "complete" && $h() !== ""`)
	return d
}

// eval evaluates JavaScript in the page (with the helpers of pageHelpers)
// and decodes its value into out, if out is not nil.
func (w *window) eval(js string, out any) {
	w.t.Helper()
	if err := w.page.eval(js, out); err != nil {
		w.t.Fatalf("%v\nin: %s", err, js)
	}
}

// wait waits until the JavaScript expression is true: it looks again at
// each change of the page and as each call to the app ends.
func (w *window) wait(js string) {
	w.t.Helper()
	w.eval(`$until(() => (`+js+`))`, nil)
}

// pageWatch runs in the page before the app: it keeps the count of the
// calls to the app under way (winRuntime) and of the dialogs closed whose
// close event has not come, and waiters are told as each ends and as the
// page changes. What the app's own refresh shows comes when
// the app looks, as it does for its user.
const pageWatch = `
window.$pending = 0;
window.$waiters = new Set();
window.$wake = () => window.$waiters.forEach((f) => f());
new MutationObserver((changes) => {
  // A dialog that closes tells the app with its close event, which comes
  // later: what the app does then is under way until it has come.
  for (const c of changes) {
    const d = c.target;
    if (c.attributeName === "open" && d instanceof HTMLDialogElement && !d.open && c.oldValue !== null) {
      window.$pending++;
      d.addEventListener("close", () => setTimeout(() => { window.$pending--; window.$wake(); }), {once: true});
    }
  }
  window.$wake();
}).observe(document, {subtree: true, childList: true, attributes: true, attributeOldValue: true, characterData: true});
`

// pageHelpers are short names the tests' JavaScript uses.
const pageHelpers = `
var $q = (s) => document.querySelector(s);
var $all = (s) => [...document.querySelectorAll(s)];
var $h = () => $q("#headline")?.textContent ?? "";
var $click = (s) => { const e = $q(s); if (!e) throw new Error("no " + s); e.click(); return true; };
var $clickText = (s, text) => { const all = $all(s), e = all.find((x) => x.textContent.trim() === text); if (!e) throw new Error("no " + s + " " + text + " among " + JSON.stringify(all.map((x) => x.textContent.trim()))); e.click(); return true; };
var $type = (s, text) => { const e = $q(s); if (!e) throw new Error("no " + s); e.value = text; e.dispatchEvent(new Event("input")); return true; };
var $answer = (text) => { $q("#confirm-input").value = text; return $click("#confirm-ok"); };
var $menu = (ref) => { const c = $q('.cell[data-ref="' + ref + '"]'); if (!c) throw new Error("no cell " + ref); c.dispatchEvent(new MouseEvent("contextmenu", {bubbles: true, cancelable: true})); return true; };
var $order = () => $all("#devices .tiles > .cell").map((c) => c.dataset.ref);
var $search = (text) => { const s = $q("#search"); s.value = text; s.dispatchEvent(new Event("input", {bubbles: true})); return true; };
var $css = (name) => getComputedStyle(document.documentElement).getPropertyValue(name).trim().toUpperCase();
var $until = (ok) => new Promise((done) => {
  const look = () => {
    let v = false;
    try { v = !!ok(); } catch (e) {}
    if (v) {
      window.$waiters.delete(look);
      done(true);
    }
  };
  window.$waiters.add(look);
  look();
});
var $settled = () => $until(() => window.$pending === 0);
`

// themes (A15): the ten colours in Dark, Light and System, kept in the
// settings; tiles, a list and the orbit; every kind of device its own icon.
func (w *window) themes(t *testing.T) {
	w.t = t
	d := w.open("en")
	// The 13 devices and this computer, first.
	w.wait(`$all("#devices .tile").length === 14 && $q("#devices .tile").dataset.id === "self"`)
	var icons int
	w.eval(`new Set($all('#devices .tile:not([data-id="self"]) svg').map((s) => s.innerHTML)).size`, &icons)
	if icons != 12 {
		t.Errorf("the 13 devices of 12 kinds show %d different icons", icons)
	}

	type pair struct{ Background, Accent string }
	type theme struct {
		Name        string
		Dark, Light pair
	}
	var themes []theme
	w.eval(`import("./tokens.js").then((m) => m.themes)`, &themes)
	if len(themes) != 12 || themes[0].Name != "board" {
		t.Fatalf("Settings offers %d themes, not twelve with the chalkboard first", len(themes))
	}
	w.eval(`$click("#settings")`, nil)
	for _, look := range []string{"dark", "light"} {
		w.eval(fmt.Sprintf(`$click('[data-appearance="%s"]')`, look), nil)
		for _, c := range themes {
			w.eval(fmt.Sprintf(`$click('[data-theme="%s"]')`, c.Name), nil)
			want := c.Dark
			if look == "light" {
				want = c.Light
			}
			var got pair
			w.eval(`({background: $css("--background"), accent: $css("--accent")})`, &got)
			if got.Background != strings.ToUpper(want.Background) || got.Accent != strings.ToUpper(want.Accent) {
				t.Errorf("%s in %s: the window's background and accent are %s and %s, not %s and %s",
					c.Name, look, got.Background, got.Accent, want.Background, want.Accent)
			}
		}
	}
	// System follows the system's choice.
	w.eval(fmt.Sprintf(`$click('[data-appearance="system"]'); $click('[data-theme=%q]')`, themes[0].Name), nil)
	for _, look := range []string{"dark", "light"} {
		w.page.call(t, "Emulation.setEmulatedMedia", map[string]any{"features": []map[string]string{{"name": "prefers-color-scheme", "value": look}}}, nil)
		want := themes[0].Dark.Background
		if look == "light" {
			want = themes[0].Light.Background
		}
		w.wait(fmt.Sprintf(`$css("--background") === %q`, strings.ToUpper(want)))
	}
	w.eval(`$click('#settings-dialog menu button')`, nil)
	w.waitSettings(d, func(s Settings) bool { return s.Appearance == "system" && s.Theme == themes[0].Name })

	w.eval(`$click('[data-layout="list"]')`, nil)
	w.wait(`$all("#devices .list .row").length === 14`)
	w.eval(`$click('[data-layout="orbit"]')`, nil)
	// The 13 devices around this computer.
	w.wait(`$q("#devices").classList.contains("fixed") && $all("#devices .node[data-id]").length === 13 && $q('#devices .hub[data-id="self"]')`)
	w.eval(`$click('[data-layout="tiles"]')`, nil)
	w.wait(`$all("#devices .tiles .tile").length === 14`)
	w.waitSettings(d, func(s Settings) bool { return s.Layout == "tiles" })
}

// waitSettings waits until the window's calls have ended, which write
// desktop.json, and checks that it holds what ok wants.
func (w *window) waitSettings(d *Desk, ok func(Settings) bool) {
	w.t.Helper()
	w.eval(`$settled()`, nil)
	var s Settings
	data, err := os.ReadFile(d.settingsPath)
	if err == nil {
		err = json.Unmarshal(data, &s)
	}
	if err != nil || !ok(s) {
		w.t.Fatalf("desktop.json holds %+v (%v)", s, err)
	}
}

// waitArranged waits until the window's calls have ended, which change
// the arrangement the member keeps, and checks that it passes ok.
func (w *window) waitArranged(ok func(string) bool) {
	w.t.Helper()
	w.eval(`$settled()`, nil)
	if b, _ := json.Marshal(w.svc.arranged()); !ok(string(b)) {
		w.t.Fatalf("the member keeps %s", b)
	}
}

// collections (A8): a new collection from a device's menu, another device
// moved in, its page, a rename, the keyboard's move, Ungroup, Back to the
// group's order; the search and the filters with more than 12 devices.
func (w *window) collections(t *testing.T) {
	w.t = t
	w.open("en")
	w.wait(`$all("#devices .tile").length === 14 && $all(".cell[draggable]").length === 14`)
	// This computer comes first, and moves as the others do.
	w.wait(`$order()[0] === "d:self" && $q('.cell[data-ref="d:self"] .tile').textContent.includes("This computer")`)

	w.eval(`$menu("d:win")`, nil)
	w.wait(`$q("#tile-menu").open`)
	w.eval(`$clickText("#tile-menu-items button", "New collection…")`, nil)
	w.wait(`$q("#confirm").open`)
	w.eval(`$answer("Work")`, nil)
	w.wait(`$all("[data-open]").some((e) => e.textContent.includes("Work"))`)
	var id string
	w.eval(`$all("[data-open]")[0].dataset.open`, &id)

	w.eval(`$menu("d:mac")`, nil)
	w.wait(`$q("#tile-menu").open`)
	w.eval(`$clickText("#tile-menu-items button", "Move to Work")`, nil)
	w.wait(`$q('[data-open]')?.textContent.includes("1 of 2 online")`)
	w.waitArranged(func(b string) bool {
		return strings.Contains(b, `"Work"`) && strings.Contains(b, `"mac"`) && strings.Contains(b, `"win"`)
	})

	// Alt and an arrow key move the focused tile.
	var before, after []string
	w.eval(`$order()`, &before)
	w.eval(`$q('.cell[data-ref="d:tv"] .tile').focus(); document.dispatchEvent(new KeyboardEvent("keydown", {key: "ArrowLeft", altKey: true, bubbles: true})); true`, nil)
	w.wait(`$order().indexOf("d:tv") === ` + fmt.Sprint(indexOf(before, "d:tv")-1))
	w.eval(`$order()`, &after)
	if len(after) != len(before) {
		t.Errorf("the keyboard's move changed the tiles from %q to %q", before, after)
	}
	// From right to left the left arrow goes on, and the tile is back.
	w.eval(`document.documentElement.dir = "rtl"; $q('.cell[data-ref="d:tv"] .tile').focus(); document.dispatchEvent(new KeyboardEvent("keydown", {key: "ArrowLeft", altKey: true, bubbles: true})); document.documentElement.dir = "ltr"; true`, nil)
	w.wait(`$order().indexOf("d:tv") === ` + fmt.Sprint(indexOf(before, "d:tv")))

	// The collection's page, then a rename from its menu.
	w.eval(fmt.Sprintf(`$click('[data-open="%s"]')`, id), nil)
	w.wait(`$q(".collection-head h2")?.textContent === "Work" && $all("#devices .tile").length === 2`)
	w.eval(fmt.Sprintf(`$click('[data-menu="c:%s"]')`, id), nil)
	w.wait(`$q("#tile-menu").open`)
	w.eval(`$clickText("#tile-menu-items button", "Rename collection…")`, nil)
	w.wait(`$q("#confirm").open && $q("#confirm-input").value === "Work"`)
	w.eval(`$answer("Office")`, nil)
	w.wait(`$q(".collection-head h2")?.textContent === "Office"`)
	w.eval(`$click("#collection-back")`, nil)

	// Ungroup, then back to the group's order.
	w.eval(fmt.Sprintf(`$menu("c:%s")`, id), nil)
	w.wait(`$q("#tile-menu").open`)
	w.eval(`$clickText("#tile-menu-items button", "Ungroup")`, nil)
	w.wait(`!$q("[data-open]") && $all("#devices .tile").length === 14`)
	// The group's order: this computer first, then the others as listed.
	var group []string
	for _, dev := range w.svc.devices {
		if dev.Self {
			group = append([]string{"d:" + dev.ID}, group...)
		} else {
			group = append(group, "d:"+dev.ID)
		}
	}
	w.eval(`$order()`, &before)
	if reflect.DeepEqual(before, group) {
		t.Fatalf("the tiles are in the group's order before Back to the group's order: %q", before)
	}
	w.eval(`$menu("d:tv")`, nil)
	w.wait(`$q("#tile-menu").open`)
	w.eval(`$clickText("#tile-menu-items button", "Back to the group's order")`, nil)
	groupJSON, _ := json.Marshal(group)
	w.wait(`JSON.stringify($order()) === ` + "`" + string(groupJSON) + "`")

	// The search finds by name and system; the filter by state.
	w.eval(`$search("macOS")`, nil)
	w.wait(`$all("#devices .tile").length === 1 && $q('#devices .tile[data-id="mac"]')`)
	w.eval(`$search("zzz")`, nil)
	w.wait(`$all("#devices .tile").length === 0 && $q("#devices").textContent.includes("No devices match.")`)
	w.eval(`$search("")`, nil)
	w.eval(`$click('[data-filter="online"]')`, nil)
	w.wait(fmt.Sprintf(`$all("#devices .tile").length === %d`, w.svc.online()))
	w.eval(`$click('[data-filter="online"]')`, nil)
	w.wait(`$all("#devices .tile").length === 14`)
}

func indexOf(s []string, v string) int {
	for i, x := range s {
		if x == v {
			return i
		}
	}
	return -1
}

// russian (A9): in Russian every text of the page is translated, and so
// are the headline and the buttons.
func (w *window) russian(t *testing.T) {
	w.t = t
	d := w.open("ru")
	w.wait(`document.documentElement.lang === "ru"`)
	var left []string
	w.eval(`$all("[data-t]").filter((e) => e.textContent === e.dataset.en).map((e) => e.dataset.en)`, &left)
	if len(left) > 0 {
		t.Errorf("in Russian these stay English: %q", left)
	}
	var sync, head string
	w.eval(`$q("#sync").getAttribute("aria-label")`, &sync)
	if want := d.T("Sync is on"); sync != want || want == "Sync is on" {
		t.Errorf("the sync switch says %q, not %q", sync, want)
	}
	w.eval(`$h()`, &head)
	if want := fmt.Sprintf(strings.ReplaceAll(d.T("%d of %d online"), "%d", "%v"), w.svc.online(), 14); head != want {
		t.Errorf("the headline says %q, not %q", head, want)
	}
}

// errors (U12, A16): a service that does not answer is one plain line;
// "Show error details" adds the error underneath, and taking it off takes
// it away; never a bare "something went wrong".
func (w *window) errors(t *testing.T) {
	w.t = t
	t.Setenv("CBB_DEBUG", "0")
	w.svc.stop()
	defer w.svc.start()
	w.open("en")
	plain := "The CBB service is not running on this computer."
	w.wait(`$h() === "The service does not answer"`)
	w.wait(fmt.Sprintf(`$q(".notice p").textContent === %q`, plain))

	// The switch shows after seven taps on the version, as on the phones.
	w.eval(`$click("#settings"); $q("#details-row").hidden`, nil)
	var hidden bool
	w.eval(`$q("#details-row").hidden`, &hidden)
	if !hidden {
		t.Error("Show error details is in sight before the taps on the version")
	}
	w.eval(`for (let i = 0; i < 7; i++) $click("#version"); $click("#details")`, nil)
	w.eval(`$click('#settings-dialog menu button')`, nil)
	w.wait(fmt.Sprintf(`$q(".notice p").textContent.startsWith(%q + "\n\n")`, plain))
	var detail string
	w.eval(`$q(".notice p").textContent`, &detail)
	if len(strings.TrimSpace(strings.TrimPrefix(detail, plain))) < 5 {
		t.Errorf("with details on the message is %q, with no error underneath", detail)
	}
	w.eval(`$click("#settings"); $click("#details")`, nil)
	w.eval(`$click('#settings-dialog menu button')`, nil)
	w.wait(fmt.Sprintf(`$q(".notice p").textContent === %q`, plain))

	var body string
	w.eval(`document.body.innerText`, &body)
	if regexp.MustCompile(`(?i)something went wrong`).MatchString(body) {
		t.Errorf("the window says something went wrong: %q", body)
	}
	w.svc.start()
	w.wait(`$h() === "` + fmt.Sprintf("%d of %d online", w.svc.online(), 14) + `"`)
}

// admin (A5, the window's side): an admin's rename asks for the name and
// runs cbb rename as the administrator; a prompt closed changes nothing
// and says nothing; a dialog cancelled runs nothing; cbb's own error is
// shown in a line.
func (w *window) admin(t *testing.T) {
	w.t = t
	t.Setenv("CBB_DEBUG", "0")
	old := adminRun
	adminRun = func(args []string, _ string, _ bool) error {
		w.mu.Lock()
		defer w.mu.Unlock()
		w.ran = append(w.ran, args)
		err := w.fail
		w.fail = nil
		return err
	}
	defer func() { adminRun = old }()
	ran := func() [][]string {
		w.mu.Lock()
		defer w.mu.Unlock()
		r := w.ran
		w.ran = nil
		return r
	}
	w.open("en")
	w.wait(`$all("#devices .tile").length === 14`)
	w.eval(`$click('.tile[data-id="tv"]')`, nil)
	w.wait(`!$q("#detail").hidden && $q('[data-action="rename"]')`)

	w.eval(`$click('[data-action="rename"]')`, nil)
	w.wait(`$q("#confirm").open && $q("#confirm-input").value === "Living room TV"`)
	w.eval(`$answer("Den TV")`, nil)
	w.wait(`$q("#message").textContent === "Renamed."`)
	if r := ran(); !reflect.DeepEqual(r, [][]string{{"rename", "tv", "Den TV"}}) {
		t.Errorf("rename ran %q", r)
	}

	w.mu.Lock()
	w.fail = errCancelled
	w.mu.Unlock()
	w.eval(`$click('[data-action="rename"]')`, nil)
	w.wait(`$q("#confirm").open`)
	w.eval(`$answer("Other TV")`, nil)
	w.wait(`$q("#message").textContent === ""`)
	if r := ran(); len(r) != 1 {
		t.Errorf("a closed prompt ran %q", r)
	}

	w.eval(`$click('[data-action="remove"]')`, nil)
	w.wait(`$q("#confirm").open && $q("#confirm-title").textContent === "Remove Living room TV?"`)
	w.eval(`$clickText("#confirm menu button", "Cancel")`, nil)
	w.wait(`!$q("#confirm").open`)
	w.eval(`$settled()`, nil)
	if r := ran(); len(r) != 0 {
		t.Errorf("a cancelled dialog ran %q", r)
	}

	w.mu.Lock()
	w.fail = cbbFailed("Detail: refused by the records\ncbb: no device named tv in the group\n", "exit status 1")
	w.mu.Unlock()
	w.eval(`$click('[data-action="remove"]')`, nil)
	w.wait(`$q("#confirm").open`)
	w.eval(`$click("#confirm-ok")`, nil)
	w.wait(`$q("#message").textContent === "no device named tv in the group"`)
	if r := ran(); !reflect.DeepEqual(r, [][]string{{"remove", "tv"}}) {
		t.Errorf("remove ran %q", r)
	}

	// Making a computer an admin: its keys are in its hardware.
	w.eval(`$click('.tile[data-id="srv"]')`, nil)
	w.wait(`$q('[data-action="admin"]')`)
	w.eval(`$click('[data-action="admin"]')`, nil)
	w.wait(`$q("#confirm").open && $q("#confirm-text").textContent.includes("hardware")`)
	w.eval(`$click("#confirm-ok")`, nil)
	w.wait(`$q("#message").textContent === "It is an admin now."`)
	if r := ran(); !reflect.DeepEqual(r, [][]string{{"admin", "srv"}}) {
		t.Errorf("make it an admin ran %q", r)
	}

	// One whose keys are in a file may be one too, after the window said what
	// that means.
	w.eval(`$click('.tile[data-id="tv"]')`, nil)
	w.wait(`$q('[data-action="admin"]') && document.body.innerText.includes("Keys in a file")`)
	w.eval(`$click('[data-action="admin"]')`, nil)
	w.wait(`$q("#confirm").open && $q("#confirm-text").textContent.includes("whoever copies that file") && !$q("#confirm-text").textContent.includes("hardware")`)
	w.eval(`$clickText("#confirm menu button", "Cancel")`, nil)
	w.wait(`!$q("#confirm").open`)
	w.eval(`$settled()`, nil)

	// Taking an admin's rights back, once the person said yes.
	w.eval(`$click('.tile[data-id="win"]')`, nil)
	w.wait(`$q('[data-action="take-admin"]') && !$q('[data-action="admin"]')`)
	w.eval(`$click('[data-action="take-admin"]')`, nil)
	w.wait(`$q("#confirm").open && $q("#confirm-text").textContent.includes("stays in the group")`)
	w.eval(`$click("#confirm-ok")`, nil)
	w.wait(`$q("#message").textContent === "It is no admin any more: it stays in the group."`)
	if r := ran(); !reflect.DeepEqual(r, [][]string{{"admin", "-revoke", "win"}}) {
		t.Errorf("remove admin rights ran %q", r)
	}
	w.eval(`$click('.tile[data-id="srv"]')`, nil)
	w.wait(`$q('[data-action="admin"]')`)

	// An admin computer may be made a hub; one that may not offers no such
	// action.
	var offers bool
	w.eval(`!!$q('[data-action="hub"]')`, &offers)
	if offers {
		t.Error("a computer that may not be a hub offers it")
	}
	// A hub of the group says so on its page.
	var page string
	w.eval(`document.body.innerText`, &page)
	if !strings.Contains(page, "This is the group's hub") {
		t.Errorf("the hub's page does not say it is the hub:\n%s", page)
	}
	// Making a device the hub is in the advanced settings, off by default.
	w.eval(`$click('.tile[data-id="mac"]')`, nil)
	w.eval(`(() => { const a = $q("#advanced"); a.checked = true; a.dispatchEvent(new Event("change")); })()`, nil)
	w.wait(`$q('[data-action="hub"]')`)
	w.eval(`$click('[data-action="hub"]')`, nil)
	w.wait(`$q("#confirm").open && $q("#confirm-text").textContent.includes("must be on there already")`)
	w.eval(`$click("#confirm-ok")`, nil)
	w.wait(`$q("#message").textContent === "It is a hub now."`)
	if r := ran(); !reflect.DeepEqual(r, [][]string{{"global", "hub", "-on", "mac"}}) {
		t.Errorf("make it a hub ran %q", r)
	}

	// A network where this computer has not met its group: the user names
	// it home from the window, as cbb network does, without a terminal.
	w.svc.mu.Lock()
	w.svc.status.Away = &control.Away{Hub: true}
	w.svc.status.Why = []control.WhyReason{{Code: "new_network", Level: "stop", Devices: []string{"mac"}}}
	w.svc.mu.Unlock()
	defer func() {
		w.svc.mu.Lock()
		w.svc.status.Away, w.svc.status.Why = nil, nil
		w.svc.mu.Unlock()
	}()
	// The window refreshes only with no dialog open: the badge shows it has
	// read the new status.
	w.wait(`!$q("#away-badge").hidden`)
	w.eval(`$click("#advanced-why")`, nil)
	w.wait(`$q("[data-local-network]") && !$q("[data-local-network]").disabled && !$q("#why-list").textContent.includes("sudo")`)
	w.eval(`$click("[data-local-network]")`, nil)
	w.wait(`$q("#message").textContent === "This network is trusted now."`)
	if r := ran(); !reflect.DeepEqual(r, [][]string{{"network"}}) {
		t.Errorf("this is my local network ran %q", r)
	}
	w.eval(`$q("#why-dialog").close(); true`, nil)

	// The group's settings, on the root: the lifetimes, each signed by cbb
	// ttl, and the admin keys, whose level files warns first.
	waitRan := func(what string, want [][]string) {
		t.Helper()
		w.eval(`$settled()`, nil)
		if r := ran(); !reflect.DeepEqual(r, want) {
			t.Errorf("%s ran %q", what, r)
		}
	}
	pick := func(id, value string) string {
		return fmt.Sprintf(`(() => { const s = $q("#%s"); s.value = %q; s.dispatchEvent(new Event("change")); return true; })()`, id, value)
	}
	w.eval(`$click("#settings"); true`, nil)
	w.wait(`$q("#settings-dialog").open && !$q("#group-box").hidden && $q("#ttl").value === "300000" && !$q("#require-attestation").checked`)
	var labels string
	w.eval(`[...$q("#ttl").options].map((o) => o.textContent).join(",") + "|" + [...$q("#secret-ttl").options].map((o) => o.textContent).join(",")`, &labels)
	if labels != "1 min,5 min,15 min,30 min,60 min|5 s,15 s,30 s,1 min" {
		t.Errorf("the lifetimes offered: %s", labels)
	}
	w.eval(pick("ttl", "900000"), nil)
	waitRan("a copy lifetime of 15 minutes", [][]string{{"ttl", "900s", "-"}})
	w.wait(`!$q("#settings-dialog").hidden && $q("#secret-ttl")`)
	w.eval(pick("secret-ttl", "15000"), nil)
	waitRan("a secret lifetime of 15 seconds", [][]string{{"ttl", "-", "15s"}})
	w.eval(`$click("#require-attestation"); true`, nil)
	waitRan("attestation required", [][]string{{"keys", "proven"}})

	// Moving the group here: who stays, every other device ticked but the
	// old main device; the key from a YubiKey with its PIN.
	w.wait(`!$q("#advanced-box").hidden`)
	w.eval(`$click("#advanced-recovery")`, nil)
	w.wait(`$q("#recover-dialog").open && $all("#recover-who input").length === 13 && $q("#recover-ok").disabled`)
	w.eval(`$q('[data-stays="tv"]').click(); $q("#recover-card").click(); true`, nil)
	w.wait(`!$q("#recover-pin").hidden && $q("#recover-key").hidden && $q("#recover-ok").disabled`)
	w.eval(`(() => { const p = $q("#recover-pin"); p.value = "123456"; p.dispatchEvent(new Event("input")); return true; })()`, nil)
	w.wait(`!$q("#recover-ok").disabled`)
	w.eval(`$click("#recover-ok")`, nil)
	waitRan("moving the group here", [][]string{{"recovery", "-leave", "tv", "-yubikey"}})
	w.wait(`!$q("#recover-dialog").open`)
	w.eval(`$click("#settings"); true`, nil)
	w.wait(`$q("#settings-dialog").open`)
	w.eval(`$click("#advanced-recovery")`, nil)
	w.wait(`$q("#recover-dialog").open && !$q("#recover-key").hidden && $q("#recover-key").value === ""`)
	w.eval(`$clickText("#recover-dialog menu button", "Cancel")`, nil)
	w.wait(`!$q("#recover-dialog").open`)
	w.eval(`$settled()`, nil)
	if r := ran(); len(r) != 0 {
		t.Errorf("a cancelled move ran %q", r)
	}

	// The main device closes the group for the devices it names (LV2); in the
	// closed group an alert says so, and leaving says what it means (LV3).
	w.eval(`$click("#settings"); true`, nil)
	w.wait(`$q("#settings-dialog").open && $q("#settings-leave").textContent === "Close the group" && $q("#leave-title").textContent === "Close the group"`)
	w.eval(`$click("#settings-leave")`, nil)
	w.wait(`$q("#confirm").open && $q("#confirm-title").textContent === "Close the group?" && $q("#confirm-text").textContent.includes("ends for every device: MacBook")`)
	w.eval(`$clickText("#confirm menu button", "Close the group")`, nil)
	waitRan("closing the group", [][]string{{"leave", "-close", "-yes"}})

	// The key for closing is gone: the window asks once more, and a no
	// changes nothing. The recovery key is named unless nobody kept one.
	closeWithoutKey := func(recovery bool) {
		w.mu.Lock()
		w.fail = errKeysGone
		w.mu.Unlock()
		w.eval(`$click("#settings-leave")`, nil)
		w.wait(`$q("#confirm").open && $q("#confirm-title").textContent === "Close the group?"`)
		w.eval(`$clickText("#confirm menu button", "Close the group")`, nil)
		w.wait(fmt.Sprintf(`$q("#confirm").open && $q("#confirm-title").textContent === "Leave the group without closing it?" && $q("#confirm-text").textContent.includes("on each of them: MacBook") && $q("#confirm-text").textContent.includes("recovery key") === %t`, recovery))
		waitRan("closing without the key", [][]string{{"leave", "-close", "-yes"}})
	}
	closeWithoutKey(true)
	w.eval(`$clickText("#confirm menu button", "Cancel")`, nil)
	w.wait(`!$q("#confirm").open`)
	w.eval(`$settled()`, nil)
	if r := ran(); len(r) != 0 {
		t.Errorf("a no to leaving without closing ran %q", r)
	}
	w.svc.mu.Lock()
	notices := w.svc.status.Notices
	w.svc.status.Notices = []control.Notice{{ID: "n", Kind: "recovery_not_saved"}}
	w.svc.mu.Unlock()
	w.open("en")
	w.eval(`$click("#settings"); true`, nil)
	w.wait(`$q("#settings-dialog").open && $q("#settings-leave").textContent === "Close the group"`)
	closeWithoutKey(false)
	w.eval(`$clickText("#confirm menu button", "Leave without closing")`, nil)
	waitRan("leaving without closing", [][]string{{"leave", "-without-closing", "-yes"}})
	w.svc.mu.Lock()
	w.svc.status.Notices = notices
	w.svc.mu.Unlock()

	w.svc.mu.Lock()
	w.svc.status.Why = []control.WhyReason{{Code: "group_closed", Level: "stop"}}
	w.svc.mu.Unlock()
	defer func() {
		w.svc.mu.Lock()
		w.svc.status.Why = nil
		w.svc.mu.Unlock()
	}()
	w.open("en")
	w.wait(`$q("#alerts .alert")?.textContent.includes("The group was closed.") && $q("#settings-leave").textContent !== "Close the group"`)
	w.wait(`$q("#sync").getAttribute("aria-pressed") === "false" && $q("#sync").disabled && $q("#sync").title === "The group was closed."`)
	w.eval(`$clickText("#alerts .buttons button", "Leave the group")`, nil)
	w.wait(`$q("#confirm").open && $q("#confirm-text").textContent.startsWith("The group is closed.")`)
	w.eval(`$clickText("#confirm menu button", "Leave")`, nil)
	waitRan("leaving the closed group", [][]string{{"leave", "-yes"}})
}

// newGroup: a new group shows its recovery key once, and stays when the
// person kept the key or, asked once more, goes without it.
func (w *window) newGroup(t *testing.T) {
	w.t = t
	w.svc.mu.Lock()
	group := w.svc.status.Group
	w.svc.status.Group = ""
	w.svc.mu.Unlock()
	old, hardware := adminRun, true
	adminRun = func(args []string, _ string, _ bool) error {
		if len(args) == 3 && !hardware {
			return errNeedsFile
		}
		want := []string{"new", "-app"}
		if !hardware {
			want = []string{"new", "-keys-in-file", "-app"}
		}
		if !slices.Equal(args[:len(args)-1], want) {
			return fmt.Errorf("ran cbb %q", args)
		}
		w.svc.mu.Lock()
		w.svc.making = "c0de"
		w.svc.mu.Unlock()
		return os.WriteFile(args[len(args)-1], []byte("c0de"), 0o600)
	}
	defer func() {
		adminRun = old
		w.svc.mu.Lock()
		w.svc.status.Group, w.svc.making, w.svc.finish = group, "", ""
		w.svc.mu.Unlock()
	}()
	answers := func() string {
		var names []string
		for _, m := range w.svc.requests() {
			if m.Op == control.OpRecoveryKey {
				names = append(names, m.Name)
			}
		}
		return strings.Join(names, " ")
	}
	before := answers()
	begin := func() {
		w.wait(`$q("#create") && !$q("#create").disabled`)
		w.eval(`$click("#create")`, nil)
		w.wait(`$q("#new-group-dialog").open && $q("#new-group-qr").naturalWidth > 0 && $q("#new-group-lines").children.length === 4 && $q("#new-group-lines").textContent.includes("EEEE FFFF")`)
	}
	made := `!$q("dialog[open]") && $q("#message").textContent.startsWith("The group is made") && !$q("#new-group-lines").textContent`
	w.open("en")

	// Print is the browser's; the answer that the sheet is kept is asked for
	// twice, and Back shows the sheet again.
	begin()
	w.eval(`(() => { window.print = () => { window.$printed = true; }; $click("#new-group-print"); return true; })()`, nil)
	w.wait(`window.$printed && $q("#new-group-dialog").open`)
	w.eval(`$clickText("#new-group-dialog menu button", "I kept it")`, nil)
	w.wait(`$q("#confirm").open && $q("#confirm-title").textContent === "Did you keep the sheet?"`)
	w.eval(`$click('#confirm button[value="cancel"]')`, nil)
	w.wait(`!$q("#confirm").open && $q("#new-group-dialog").open`)
	w.eval(`$clickText("#new-group-dialog menu button", "I kept it")`, nil)
	w.wait(`$q("#confirm").open`)
	w.eval(`$click("#confirm-ok")`, nil)
	w.wait(made)

	// Left without keeping it, by the button or the Escape key: a warning
	// first.
	begin()
	w.eval(`$q("#new-group-dialog").close(); true`, nil)
	w.wait(`$q("#confirm").open && $q("#confirm-text").textContent.startsWith("Without it, losing this device")`)
	w.eval(`$click('#confirm button[value="cancel"]')`, nil)
	w.wait(`!$q("#confirm").open && $q("#new-group-dialog").open`)
	w.eval(`$clickText("#new-group-dialog menu button", "Leave without saving")`, nil)
	w.wait(`$q("#confirm").open && $q("#confirm-text").textContent.startsWith("Without it, losing this device")`)
	w.eval(`$click("#confirm-ok")`, nil)
	w.wait(made)

	// A computer without hardware for the group's keys: nothing is made until
	// the person agrees to a file.
	hardware = false
	w.wait(`$q("#create") && !$q("#create").disabled`)
	w.eval(`$click("#create")`, nil)
	w.wait(`$q("#confirm").open && $q("#confirm-title").textContent === "Keep the group's keys in a file?" && $q("#confirm-text").textContent.includes("Whoever copies that file")`)
	w.eval(`$click('#confirm button[value="cancel"]')`, nil)
	w.wait(`!$q("dialog[open]") && !$q("#create").disabled`)
	w.eval(`$click("#create")`, nil)
	w.wait(`$q("#confirm").open`)
	w.eval(`$click("#confirm-ok")`, nil)
	w.wait(`$q("#new-group-dialog").open`)
	w.eval(`$clickText("#new-group-dialog menu button", "I kept it")`, nil)
	w.wait(`$q("#confirm").open`)
	w.eval(`$click("#confirm-ok")`, nil)
	w.wait(made)
	hardware = true

	// The disk took nothing: the window says so, and shows the sheet again.
	w.svc.mu.Lock()
	w.svc.finish = "the disk is full"
	w.svc.mu.Unlock()
	begin()
	w.eval(`$clickText("#new-group-dialog menu button", "I kept it")`, nil)
	w.wait(`$q("#confirm").open`)
	w.eval(`$click("#confirm-ok")`, nil)
	w.wait(`$q("#confirm").open && $q("#confirm-ok").textContent === "Back"`)
	w.eval(`$click("#confirm-ok")`, nil)
	w.wait(`!$q("#confirm").open && $q("#new-group-dialog").open`)

	// The service let go of the group: the window says so and is done.
	w.svc.mu.Lock()
	w.svc.making = "another"
	w.svc.mu.Unlock()
	w.eval(`$clickText("#new-group-dialog menu button", "I kept it")`, nil)
	w.wait(`$q("#confirm").open`)
	w.eval(`$click("#confirm-ok")`, nil)
	w.eval(`$settled()`, nil)
	w.wait(`!$q("dialog[open]") && $q("#message").textContent.startsWith("This was not finished. Start it again.")`)

	want := "show saved show skip show saved show saved show saved show"
	if got := strings.TrimSpace(strings.TrimPrefix(answers(), before)); got != want {
		t.Errorf("the service heard %q, want %q", got, want)
	}
}

// joinGroup joins a group from a computer in none, from the start window:
// it shows this computer's code and digits or takes the code of the main
// device, and a joining that the person cancels is left.
func (w *window) joinGroup(t *testing.T) {
	w.t = t
	t.Setenv("CBB_DEBUG", "0")
	w.svc.mu.Lock()
	group := w.svc.status.Group
	w.svc.status.Group = ""
	w.svc.mu.Unlock()
	defer func() {
		w.svc.mu.Lock()
		w.svc.status.Group = group
		w.svc.mu.Unlock()
	}()
	type run struct {
		args []string
		in   string
	}
	ran := make(chan run, 4)
	old := adminRun
	adminRun = func(args []string, in string, _ bool) error {
		ran <- run{args, in}
		return nil
	}
	defer func() { adminRun = old }()
	w.open("en")
	w.wait(`$q("#join") && !$q("#join").disabled && $q("#create") && $q("#recovery")`)
	var inSight bool
	w.eval(`!$q("#switches").hidden || !$q("#add").hidden`, &inSight)
	if inSight {
		t.Error("the switches or + show on the start window")
	}

	// After a group that is over the start window says why, until the next
	// one; a computer that left by itself has nothing to read here.
	var line bool
	w.eval(`!!$q("#over")`, &line)
	if line {
		t.Error("the start window speaks of a group that is over in no such case")
	}
	why := func(code string) {
		w.svc.mu.Lock()
		w.svc.status.Why = []control.WhyReason{{Code: code, Level: "stop"}}
		w.svc.mu.Unlock()
		w.open("en")
	}
	why("removed")
	w.wait(`$q("#over")?.textContent === "This device was removed from the group. It can join a group again." && !$q("#join").disabled`)
	why("group_closed")
	w.wait(`$q("#over")?.textContent === "The group was closed. This device can join a group again." && !$q("#join").disabled`)
	why("not_in_group")
	w.wait(`$q("#join") && !$q("#join").disabled && !$q("#over")`)

	// The notice of what the computer allows once it joins comes first;
	// cancelled there, nothing more is asked.
	w.eval(`$click("#join")`, nil)
	w.wait(`$q("#join-notice").open && $q("#join-notice").textContent.includes("allows everything")`)
	w.eval(`$clickText("#join-notice menu button", "Cancel")`, nil)
	w.wait(`!$q("#join-notice").open && !$q("#confirm").open`)

	// The join window shows this computer's own code and digits, for the main
	// device: cbb pair -app begins that and writes its code into a file.
	shows := pairingState{State: "show", QR: "cbb://joiner?x", Digits: "12345678", Expires: time.Now().Add(5 * time.Minute).UnixMilli()}
	adminRun = func(args []string, in string, _ bool) error {
		ran <- run{args, in}
		if len(args) != 3 || args[0] != "pair" || args[1] != "-app" || in != "" {
			return fmt.Errorf("ran %q with %q", args, in)
		}
		return os.WriteFile(args[2], []byte(w.svc.begins(shows)), 0o600)
	}
	join := func(hide string) {
		t.Helper()
		w.wait(`!$q("#join").disabled`)
		w.eval(`$click("#join")`, nil)
		w.wait(`$q("#join-notice").open`)
		w.eval(hide+`$clickText("#join-notice menu button", "Continue")`, nil)
		<-ran
		w.wait(`$q("#join-dialog").open && !$q("#join-code").hidden`)
	}
	before := len(w.svc.did())
	// Cancelled: the process is left, and the window says nothing.
	join("")
	w.wait(`$q("#join-qr").src.startsWith("data:image/png") && $q("#join-text").textContent === "cbb://joiner?x" && $q("#join-digits").textContent === "1234 5678"`)
	w.wait(`$q("#join-ok").disabled && $q("#join-ends").textContent.includes("5") && $q("#join-again").hidden`)
	w.eval(`$clickText("#join-dialog menu button", "Cancel")`, nil)
	w.wait(`!$q("#join-dialog").open && $q("#message").textContent === ""`)
	w.eval(`$settled()`, nil)

	// Digits of no use: why, in their place, and other ones only when the
	// person asks. The QR code stays. Then the main device asks its person.
	join("")
	useless := shows
	useless.Error, useless.Reason = "Other digits were typed on the main device. Show new digits here.", "join/digits_wrong"
	w.svc.stands(useless)
	w.wait(`$q("#join-digits").hidden && !$q("#join-qr").hidden && $q("#join-error").textContent.startsWith("Other digits were typed")`)
	w.wait(`!$q("#join-digits-new").hidden`)
	w.eval(`$click("#join-digits-new")`, nil)
	w.wait(`$q("#join-digits").textContent === "9999 8888" && !$q("#join-digits").hidden && $q("#join-digits-new").hidden && $q("#join-error").hidden`)
	w.svc.stands(pairingState{State: "asked"})
	w.wait(`$q("#join-code").hidden && $q("#join-type").hidden && $q("#join-say").textContent === "Confirm on the main device."`)

	// It fails: why, and another try begins again.
	w.svc.stands(pairingState{State: "lost"})
	w.wait(`$q("#join-error").textContent.startsWith("The main device is out of reach.") && !$q("#join-again").hidden`)
	w.eval(`$click("#join-again")`, nil)
	w.wait(`!$q("#join-code").hidden && $q("#join-error").hidden`)

	// By the code of the main device, which Enter takes too. Don't show again
	// keeps the notice away from then on.
	w.eval(`$click('#join-dialog button[value="cancel"]')`, nil)
	w.eval(`$settled()`, nil)
	join(`$click("#join-notice-hide"); `)
	w.eval(`$type("#join-typed", " 12345678 "); $q("#join-typed").dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", cancelable: true })); true`, nil)
	w.wait(`$q("#join-say").textContent === "Looking for the device…"`)
	w.svc.stands(pairingState{State: "done"})
	w.wait(`!$q("#join-dialog").open && $q("#message").textContent === "Joined the group."`)
	w.eval(`$settled()`, nil)
	want := []string{"close", "digits", "typed", "close", "typed 12345678", "close"}
	if got := w.svc.did()[before:]; !slices.Equal(got, want) {
		t.Errorf("the person's part was %q, not %q", got, want)
	}

	// With an invitation: its text and yes to sync over the internet go on
	// standard input, cbb writes the fingerprint into the window's file,
	// and the window shows it until the join ends.
	release := make(chan bool)
	adminRun = func(args []string, in string, _ bool) error {
		ran <- run{args, in}
		if len(args) != 5 || args[3] != "-app" {
			return nil
		}
		if err := os.WriteFile(args[4], []byte(`{"fingerprint":"AAAA BBBB CCCC"}`+"\n"), 0o600); err != nil {
			return err
		}
		for {
			select {
			case ok := <-release:
				if ok {
					return nil
				}
				return errors.New("cbb: cancelled")
			case <-time.After(50 * time.Millisecond):
				if _, err := os.Stat(args[4]); err != nil {
					return errors.New("cbb: cancelled")
				}
			}
		}
	}
	w.wait(`!$q("#join-invite").disabled`)
	w.eval(`$click("#join-invite")`, nil)
	w.wait(`$q("#join-invite-dialog").open && $q("#join-invite-ok").disabled && !$q("#join-invite-paste").hidden`)
	w.eval(`$type("#join-invite-text", "https://example.com")`, nil)
	w.wait(`$q("#join-invite-ok").disabled`)
	w.eval(`$type("#join-invite-text", " cbb://join#abc\n")`, nil)
	w.wait(`!$q("#join-invite-ok").disabled`)
	w.eval(`$click("#join-invite-ok")`, nil)
	if r := <-ran; !reflect.DeepEqual(r.args[:4], []string{"pair", "-invite", "-", "-app"}) || r.in != "cbb://join#abc\nyes\n" {
		t.Errorf("the join by invitation ran %q with %q", r.args, r.in)
	}
	w.wait(`$q("#join-invite-dialog").open && !$q("#join-invite-shown").hidden && $q("#join-invite-fingerprint").textContent === "AAAA BBBB CCCC"`)
	release <- true
	w.wait(`!$q("#join-invite-dialog").open && $q("#message").textContent === "Joined the group."`)

	// Given up: Cancel removes the file, cbb hangs up, and nothing is said.
	w.wait(`!$q("#join-invite").disabled`)
	w.eval(`$click("#join-invite")`, nil)
	w.wait(`$q("#join-invite-dialog").open`)
	w.eval(`$type("#join-invite-text", "cbb://join#abc") && $click("#join-invite-ok")`, nil)
	<-ran
	w.wait(`$q("#join-invite-dialog").open && !$q("#join-invite-shown").hidden`)
	w.eval(`$clickText("#join-invite-dialog menu button", "Cancel")`, nil)
	w.wait(`!$q("#join-invite-dialog").open && !$q("#join-invite").disabled`)
	w.eval(`$settled()`, nil)
	var msg string
	w.eval(`$q("#message").textContent`, &msg)
	if msg != "" && msg != "Joined the group." {
		t.Errorf("a join given up says %q", msg)
	}
	// A cancelled paste runs nothing.
	w.wait(`!$q("#join-invite").disabled`)
	w.eval(`$click("#join-invite")`, nil)
	w.wait(`$q("#join-invite-dialog").open`)
	w.eval(`$clickText("#join-invite-dialog menu button", "Cancel")`, nil)
	w.wait(`!$q("#join-invite-dialog").open`)
	w.eval(`$settled()`, nil)
	select {
	case r := <-ran:
		t.Errorf("a cancelled join by invitation ran %q", r.args)
	default:
	}
}

// notices: the member's notices about the group show among the alerts, a
// sentence each with the devices by name, and Hide, where the notice may
// be hidden, asks the service to hide it with no administrator.
func (w *window) notices(t *testing.T) {
	w.t = t
	w.svc.mu.Lock()
	w.svc.status.Notices = []control.Notice{
		{ID: "change_arriving", Kind: "change_arriving"},
		{ID: "left/mac/1", Kind: "device_left", Args: map[string]any{"device": "gone", "name": "Old Mac"}, Dismissable: true},
		{ID: "x", Kind: "a kind of a later version"},
	}
	w.svc.mu.Unlock()
	defer func() {
		w.svc.mu.Lock()
		w.svc.status.Notices = nil
		w.svc.mu.Unlock()
	}()
	w.open("en")
	w.wait(`$q("#alerts .notice-line") !== null`)
	var lines []string
	w.eval(`[...document.querySelectorAll("#alerts .notice-line p")].map((p) => p.textContent)`, &lines)
	want := []string{
		"ⓘ A change of the group's main device is on its way.",
		"ⓘ Old Mac left the group.",
	}
	if !reflect.DeepEqual(lines, want) {
		t.Errorf("the notices read %q", lines)
	}
	var hides int
	w.eval(`document.querySelectorAll("#alerts .notice-line button").length`, &hides)
	if hides != 1 {
		t.Errorf("%d notices offer Hide, want the one that may be hidden", hides)
	}
	w.eval(`$click("#alerts .notice-line button")`, nil)
	w.wait(`[...document.querySelectorAll("#alerts .notice-line p")].length === 1`)
	w.svc.mu.Lock()
	var asked []control.Header
	for _, m := range w.svc.asked {
		if m.Op == control.OpDismiss {
			asked = append(asked, m.Header)
		}
	}
	w.svc.mu.Unlock()
	if len(asked) != 1 || asked[0].Value != "left/mac/1" {
		t.Errorf("Hide asked %+v", asked)
	}
}

// anAdmin: a computer that is an admin and not the main device is offered
// what the service lists and nothing that only the main device does.
func (w *window) anAdmin(t *testing.T) {
	w.t = t
	w.svc.mu.Lock()
	devices := w.svc.devices
	w.svc.devices = slices.Clone(devices)
	for i := range w.svc.devices {
		w.svc.devices[i].Root = w.svc.devices[i].ID == "iphone"
		w.svc.devices[i].Actions = []string{"mute"}
	}
	w.svc.mu.Unlock()
	defer func() {
		w.svc.mu.Lock()
		w.svc.devices = devices
		w.svc.mu.Unlock()
	}()
	w.open("en")
	w.wait(`$all("#devices .tile").length === 14`)
	w.eval(`$click('.tile[data-id="tv"]')`, nil)
	w.wait(`!$q("#detail").hidden && $q('[data-action="mute"]')`)
	var offered int
	w.eval(`document.querySelectorAll('[data-action="rename"], [data-action="remove"], [data-action="admin"], [data-action="take-admin"]').length`, &offered)
	if offered != 0 {
		t.Errorf("%d changes of the group are offered to an admin", offered)
	}
	w.eval(`$click("#settings"); true`, nil)
	w.wait(`$q("#settings-dialog").open && $q("#group-box").hidden`)
}

// switches: the house turns sync off and on with no administrator, and
// holding it picks a time; the globe asks before it turns sync away from
// home on, and waits while sync is off.
func (w *window) switches(t *testing.T) {
	w.t = t
	t.Setenv("CBB_DEBUG", "0")
	old := adminRun
	var ranMu sync.Mutex
	var ran [][]string
	adminRun = func(args []string, _ string, _ bool) error {
		ranMu.Lock()
		defer ranMu.Unlock()
		ran = append(ran, args)
		return nil
	}
	defer func() { adminRun = old }()
	w.open("en")
	w.wait(`!$q("#switches").hidden && $q("#sync").getAttribute("aria-pressed") === "true" && !$q("#away").disabled`)

	// Each step waits for its action's message, not only for the switch: the
	// switch follows the service's state, which changes before the action
	// ends, and the window takes one action at a time.
	w.eval(`$click("#sync")`, nil)
	w.wait(`$q("#sync").getAttribute("aria-pressed") === "false" && $q("#away").disabled && $q("#message").textContent.startsWith("Sync is off here")`)
	if h := w.svc.lastSync(); h.On == nil || *h.On || h.ForMS != 0 {
		t.Errorf("the house sent %+v", h)
	}
	w.eval(`$click("#sync")`, nil)
	w.wait(`$q("#sync").getAttribute("aria-pressed") === "true" && $q("#message").textContent.startsWith("Sync is on here")`)
	// Held, it asks for how long.
	w.eval(`$q("#sync").dispatchEvent(new MouseEvent("contextmenu", {bubbles: true, cancelable: true})); true`, nil)
	w.wait(`$q("#mute-dialog").open`)
	w.eval(`$clickText("#mute-dialog .menu-items button", "For an hour")`, nil)
	w.wait(`$q("#sync").getAttribute("aria-pressed") === "false" && $q("#message").textContent.startsWith("Sync is off here")`)
	if h := w.svc.lastSync(); h.On == nil || *h.On || h.ForMS != 3600000 {
		t.Errorf("an hour sent %+v", h)
	}
	w.eval(`$click("#sync")`, nil)
	w.wait(`$q("#sync").getAttribute("aria-pressed") === "true" && $q("#message").textContent.startsWith("Sync is on here")`)

	// The button in the corner of this computer's tile is the house too.
	w.eval(`$click('.mute-corner[data-mute="self"]')`, nil)
	w.wait(`$q('.mute-corner[data-mute="self"]').getAttribute("aria-pressed") === "true" && $q('.tile[data-id="self"]').classList.contains("muted") && $q("#message").textContent.startsWith("Sync is off here")`)
	if h := w.svc.lastSync(); h.On == nil || *h.On || h.ForMS != 0 {
		t.Errorf("the tile's corner sent %+v", h)
	}
	w.eval(`$click('.mute-corner[data-mute="self"]')`, nil)
	w.wait(`$q('.mute-corner[data-mute="self"]').getAttribute("aria-pressed") === "false" && $q("#message").textContent.startsWith("Sync is on here")`)
	// On another device's tile, held, it asks how long the admin mutes it
	// for the group, and opens no tile menu.
	w.eval(`$q('.mute-corner[data-mute="mac"]').dispatchEvent(new MouseEvent("contextmenu", {bubbles: true, cancelable: true})); true`, nil)
	w.wait(`$q("#mute-dialog").open && !$q("#tile-menu")?.open`)
	w.eval(`$clickText("#mute-dialog .menu-items button", "For 15 minutes")`, nil)
	w.wait(`$q("#message").textContent.startsWith("It is muted") && $all("#devices .tile").length === 14`)

	// The globe asks first; Cancel runs nothing.
	w.eval(`$click("#away")`, nil)
	w.wait(`$q("#confirm").open && $q("#confirm-title").textContent === "Turn Internet on?"`)
	w.eval(`$clickText("#confirm menu button", "Cancel")`, nil)
	w.wait(`!$q("#confirm").open`)
	w.eval(`$click("#away")`, nil)
	w.wait(`$q("#confirm").open`)
	w.eval(`$click("#confirm-ok")`, nil)
	w.wait(`$q("#message").textContent === "Sync over the internet is on."`)
	ranMu.Lock()
	got := ran
	ranMu.Unlock()
	if !reflect.DeepEqual(got, [][]string{{"mute", "-on", "mac", "-for", "900000ms"}, {"global", "on"}}) {
		t.Errorf("the corner and the globe ran %q", got)
	}
}

// add: + shows the code of the main device and takes the digits of the new
// one, whose name the person confirms; closing the dialog leaves it, and lets
// nobody in; a device that joined closes it.
func (w *window) add(t *testing.T) {
	w.t = t
	old := adminRun
	ran := make(chan []string, 8)
	adminRun = func(a []string, _ string, _ bool) error {
		ran <- a
		if slices.Equal(a, []string{"network"}) {
			return nil
		}
		if len(a) != 3 || a[0] != "pair" || a[1] != "-app" {
			return fmt.Errorf("ran %q", a)
		}
		return os.WriteFile(a[2], []byte(w.svc.begins(pairingState{State: "show", QR: "cbb://pair?x"})), 0o600)
	}
	defer func() { adminRun = old }()
	w.open("en")
	w.wait(`!$q("#add").hidden`)
	before := len(w.svc.did())
	open := func() {
		t.Helper()
		w.eval(`$click("#add")`, nil)
		<-ran
		w.wait(`$q("#add-dialog").open && !$q("#add-code").hidden && $q("#add-qr").src.startsWith("data:image/png;base64,")`)
	}

	// What is no code is said; this computer shows its code again if asked.
	open()
	w.wait(`$q("#add-digits").hidden && $q("#add-digits-new").hidden && $q("#add-ok").disabled && $q("#add-text").textContent === "cbb://pair?x"`)
	w.eval(`$type("#add-typed", "1234"); $click("#add-ok")`, nil)
	w.wait(`$q("#add-error").textContent.startsWith("These are not the digits of a new device.") && $q("#add-code").hidden && $q("#add-typed").value === ""`)
	w.eval(`$click("#add-again")`, nil)
	w.wait(`$q("#add-text").textContent === "cbb://pair?again" && !$q("#add-code").hidden && $q("#add-error").hidden`)

	// Digits of another device: the field takes the next ones.
	w.eval(`$type("#add-typed", "12345678"); $click("#add-ok")`, nil)
	w.wait(`$q("#add-say").textContent === "Looking for the device…" && $q("#add-code").hidden && $q("#add-type").hidden && $q("#add-error").hidden`)
	w.svc.stands(pairingState{State: "failed", Error: "These are not the digits of the new device.", Reason: "join/wrong_digits"})
	w.wait(`$q("#add-error").textContent.includes("Show new digits on it") && !$q("#add-type").hidden && !$q("#add-again").hidden`)
	w.eval(`$type("#add-typed", "12345678"); $click("#add-ok")`, nil)
	w.wait(`$q("#add-error").hidden && $q("#add-type").hidden`)

	// A code with no address in one of this computer's networks: another one
	// comes once the person trusts that network.
	w.eval(`$clickText("#add-dialog menu button", "Cancel")`, nil)
	w.eval(`$settled()`, nil)
	open()
	w.wait(`$q("#add-strange").hidden`)
	w.svc.stands(pairingState{State: "show", QR: "cbb://pair?x", Strange: []string{"eth1"}})
	w.wait(`!$q("#add-strange").hidden && $q("#add-strange").textContent.includes("none of the group's")`)
	w.eval(`$click("#add-trust")`, nil)
	if a := <-ran; !slices.Equal(a, []string{"network"}) {
		t.Errorf("the button for the network ran %q", a)
	}
	w.wait(`$q("#add-text").textContent === "cbb://pair?again" && $q("#add-strange").hidden`)

	// Closed at the question: the device hears no.
	w.svc.stands(pairingState{State: "confirm", Name: "laptop"})
	w.wait(`$q("#add-say").textContent === "Add laptop?" && $q("#add-ok").textContent === "Add" && !$q("#add-ok").disabled`)
	w.wait(`$q("#add-device").textContent === "The device says: Kind unknown · Key location unknown" && !$q("#add-device").hidden`)
	w.eval(`$clickText("#add-dialog menu button", "Cancel")`, nil)
	w.wait(`!$q("#add-dialog").open && $q("#message").textContent === ""`)
	w.eval(`$settled()`, nil)

	// Confirmed: the dialog closes once the device has all it needs.
	open()
	w.svc.stands(pairingState{State: "confirm", Name: "laptop", Kind: "computer", Store: "file"})
	w.wait(`$q("#add-say").textContent === "Add laptop?" && $q("#add-device").textContent === "The device says: Computer · Keys in a file"`)
	w.eval(`$click("#add-ok")`, nil)
	w.wait(`$q("#add-say").textContent === "Waiting for laptop…" && $q("#add-ok").hidden && $q("#add-device").hidden`)
	w.svc.stands(pairingState{State: "done", Name: "laptop"})
	w.wait(`!$q("#add-dialog").open && $q("#message").textContent === "laptop joined the group."`)
	w.eval(`$settled()`, nil)
	did := w.svc.did()[before:]
	want := []string{"typed 1234", "typed", "typed 12345678", "typed 12345678", "close", "typed", "no", "close", "yes", "close"}
	if !slices.Equal(did, want) {
		t.Errorf("the person's part was %q, not %q", did, want)
	}
}

// fakeService answers the window's status and devices requests on a
// control socket, and can stop listening, as a service that is not
// running.
type fakeService struct {
	t       *testing.T
	path    string
	status  control.Status
	devices []control.Device
	mu      sync.Mutex
	ln      net.Listener
	// sync is the last sync request.
	sync control.Header
	// arrangement is the user's order of the tiles, as the member keeps it.
	arrangement Arrangement
	// asked are the mute, unmute, bug and recovery key requests, with their
	// payloads.
	asked []control.Message
	// bug is the bug report OpBug answers, nil for none.
	bug []byte
	// making is the code of the group being made, and finish the error of the
	// next answer about its recovery key, "" for none.
	making, finish string
	// pairing is where the joining under way stands, and pairs how many there
	// were: the last one's code is its number.
	pairing pairingState
	pairs   int
}

// stands has the joining be at p: news for who follows it.
func (s *fakeService) stands(p pairingState) {
	s.mu.Lock()
	defer s.mu.Unlock()
	p.Version = s.pairing.Version + 1
	s.pairing = p
}

// begins begins a joining at p, as cbb pair -app does, and returns its code.
func (s *fakeService) begins(p pairingState) string {
	s.mu.Lock()
	defer s.mu.Unlock()
	return s.beginsLocked(p)
}

func (s *fakeService) beginsLocked(p pairingState) string {
	s.pairs++
	p.Version = 1
	s.pairing = p
	return strconv.Itoa(s.pairs)
}

// did returns what was done with the joinings so far but waiting for news.
func (s *fakeService) did() []string {
	var did []string
	for _, m := range s.requests() {
		if m.Op == control.OpProcess {
			did = append(did, strings.TrimSpace(m.Name+" "+string(m.Payload)))
		}
	}
	return did
}

// joins answers the person's part in the joining m.Code, as the service does.
func (s *fakeService) joins(m *control.Message, a *control.Message) {
	if m.Name == "next" {
		time.Sleep(20 * time.Millisecond)
	}
	s.mu.Lock()
	defer s.mu.Unlock()
	if m.Name != "next" {
		s.asked = append(s.asked, *m)
	}
	if m.Code != strconv.Itoa(s.pairs) {
		a.Error, a.Detail = "There is no such process.", "process/unknown"
		return
	}
	p := &s.pairing
	a.Code = m.Code
	switch typed := string(m.Payload); {
	case m.Name == "next":
	case m.Name == "close":
		s.pairs++
	case m.Name == "yes":
		*p = pairingState{Version: p.Version + 1, State: "connecting", Name: p.Name}
	case m.Name == "no":
		*p = pairingState{Version: p.Version + 1, State: "closed"}
	case m.Name == "digits":
		*p = pairingState{Version: p.Version + 1, State: "show", QR: p.QR, Digits: "99998888", Expires: p.Expires}
	case typed == "12345678":
		a.Code = s.beginsLocked(pairingState{State: "connecting"})
	case typed == "":
		a.Code = s.beginsLocked(pairingState{State: "show", QR: "cbb://pair?again"})
	default:
		a.Code = s.beginsLocked(pairingState{State: "failed", Error: "These are not digits.", Reason: "join/digits"})
	}
	if p.State == "lost" {
		a.Error, a.Detail = "The main device is out of reach.", "join/lost"
		return
	}
	a.Payload, _ = json.Marshal(p)
}

// requests returns the mute, unmute and bug requests so far.
func (s *fakeService) requests() []control.Message {
	s.mu.Lock()
	defer s.mu.Unlock()
	return append([]control.Message(nil), s.asked...)
}

// arranged is the stand-in's stored arrangement.
func (s *fakeService) arranged() Arrangement {
	s.mu.Lock()
	defer s.mu.Unlock()
	return arrangeFor(s.arrangement, s.status.Group)
}

// view answers view and arrange as the member does (member/src/view.rs):
// the tiles in the user's order, each with its device.
func (s *fakeService) view(op *ArrangeOp) (json.RawMessage, error) {
	s.mu.Lock()
	defer s.mu.Unlock()
	a := arrangeFor(s.arrangement, s.status.Group)
	var ids []string
	self := ""
	byID := map[string]control.Device{}
	for _, d := range s.devices {
		ids = append(ids, d.ID)
		byID[d.ID] = d
		if d.Self {
			self = d.ID
		}
	}
	a.Prune(ids)
	if op != nil {
		if err := a.Apply(*op, ids, self); err != nil {
			return nil, err
		}
	}
	s.arrangement = a
	type coll struct {
		ID      string           `json:"id"`
		Name    string           `json:"name"`
		Devices []control.Device `json:"devices"`
	}
	type tile struct {
		Device     *control.Device `json:"device,omitempty"`
		Collection *coll           `json:"collection,omitempty"`
	}
	var tiles []tile
	for _, it := range a.View(ids, self) {
		if it.Collection == nil {
			d := byID[it.Device]
			tiles = append(tiles, tile{Device: &d})
			continue
		}
		c := &coll{ID: it.Collection.ID, Name: it.Collection.Name, Devices: []control.Device{}}
		for _, id := range it.Collection.Devices {
			c.Devices = append(c.Devices, byID[id])
		}
		tiles = append(tiles, tile{Collection: c})
	}
	return json.Marshal(map[string]any{"tiles": tiles, "custom": len(a.Items) > 0})
}

func (s *fakeService) lastSync() control.Header {
	s.mu.Lock()
	defer s.mu.Unlock()
	return s.sync
}

func newFakeService(t *testing.T) *fakeService {
	dir, err := os.MkdirTemp("", "cbbui")
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { os.RemoveAll(dir) })
	s := &fakeService{t: t, path: filepath.Join(dir, "c.sock"),
		status: control.Status{Device: "self", Group: "cbb-7f3a", Role: "member", OS: "linux", Mode: "shared"},
		devices: []control.Device{
			{ID: "self", Name: "This PC", Role: "member", Store: "hardware", Caps: []string{"admin", "dials", "hub"}, OS: "linux", Admin: true, Root: true, Self: true, Online: true, Listed: true},
			{ID: "mac", Name: "MacBook", Role: "member", Store: "hardware", Caps: []string{"admin", "dials", "hub"}, OS: "macos", OSVersion: "26.1", Online: true, Listed: true, MayHub: true},
			{ID: "win", Name: "Windows PC", Role: "member", Store: "hardware", Caps: []string{"admin", "dials", "hub"}, OS: "windows", Admin: true, Listed: true},
			{ID: "iphone", Name: "iPhone", Role: "phone", Store: "hardware", OS: "ios", Admin: true, Online: true, Listed: true},
			{ID: "pixel", Name: "Pixel", Role: "phone", Store: "hardware", OS: "android", Online: true, Listed: true},
			{ID: "ipad", Name: "iPad", Role: "phone", Store: "hardware", OS: "ios", Form: "tablet", Listed: true},
			{ID: "tv", Name: "Living room TV", Role: "member", Store: "file", Caps: []string{"admin", "dials", "hub"}, OS: "linux", Form: "tv", Online: true, Listed: true},
			{ID: "nano", Name: "Nano", Role: "member", Store: "file", OS: "none", Listed: true},
			{ID: "srv", Name: "Home server", Role: "member", Store: "hardware", Caps: []string{"admin", "dials", "hub"}, OS: "linux", Form: "server", Online: true, Listed: true, Hub: true},
			{ID: "gate", Name: "Router", Role: "member", Store: "hardware", Caps: []string{"admin", "dials", "hub"}, OS: "linux", Form: "router", Listed: true},
			{ID: "deck", Name: "Steam Deck", Role: "member", Store: "hardware", Caps: []string{"admin", "dials", "hub"}, OS: "linux", Form: "console", Online: true, Listed: true},
			{ID: "watch", Name: "Watch", Role: "watch", OS: "watchos", Listed: true},
			{ID: "next", Name: "ZX Next", Role: "member", Form: "retro", Listed: true},
			{ID: "box", Name: "Box", Role: "member", Store: "file", Caps: []string{"admin", "dials", "hub"}, OS: "linux", Form: "other", Listed: true},
		}}
	for i := range s.devices {
		s.devices[i].Actions = rootActions(s.devices[i])
	}
	s.start()
	t.Cleanup(s.stop)
	return s
}

// rootActions is what the service's list lets this computer, the root, do
// to d (roster::actions in the member), with every device that is no admin
// having its keys in hardware.
func rootActions(d control.Device) []string {
	if d.Self {
		return []string{"rename", "mute"}
	}
	if d.Admin {
		return []string{"rename", "remove", "mute", "take_admin"}
	}
	return []string{"rename", "remove", "mute", "make_admin"}
}

// online counts the devices online, this one with them.
func (s *fakeService) online() int {
	n := 0
	for _, d := range s.devices {
		if d.Online || d.Self {
			n++
		}
	}
	return n
}

func (s *fakeService) start() {
	s.mu.Lock()
	defer s.mu.Unlock()
	if s.ln != nil {
		return
	}
	os.Remove(s.path)
	ln, err := net.Listen("unix", s.path)
	if err != nil {
		s.t.Fatal(err)
	}
	s.ln = ln
	go func() {
		for {
			c, err := ln.Accept()
			if err != nil {
				return
			}
			go s.serve(c)
		}
	}()
}

func (s *fakeService) stop() {
	s.mu.Lock()
	defer s.mu.Unlock()
	if s.ln != nil {
		s.ln.Close()
		s.ln = nil
		os.Remove(s.path)
	}
}

func (s *fakeService) serve(c net.Conn) {
	defer c.Close()
	m, err := control.NewReader(c).Read()
	if err != nil {
		return
	}
	a := &control.Message{Header: control.Header{Done: true}}
	switch m.Op {
	case control.OpStatus:
		s.mu.Lock()
		st := s.status
		s.mu.Unlock()
		a.Status = &st
	case control.OpDevices:
		a.Devices = s.devices
	case control.OpView, control.OpArrange:
		var op *ArrangeOp
		if m.Op == control.OpArrange {
			op = new(ArrangeOp)
			if err := json.Unmarshal(m.Arrange, op); err != nil {
				a.Error = err.Error()
				break
			}
		}
		v, err := s.view(op)
		if err != nil {
			a.Error = err.Error()
			break
		}
		a.View = v
	case control.OpSync:
		s.mu.Lock()
		s.sync = m.Header
		s.status.Mode, s.status.SyncUntilMS = "shared", 0
		if m.On != nil && !*m.On {
			s.status.Mode = "own"
			if m.ForMS > 0 {
				s.status.SyncUntilMS = time.Now().UnixMilli() + m.ForMS
			}
		}
		s.mu.Unlock()
	case control.OpRecoveryKey:
		s.mu.Lock()
		s.asked = append(s.asked, *m)
		if m.Code != s.making {
			a.Error, a.Detail = "there is no such process", "process/unknown: there is no such process"
		} else if m.Name == control.RecoveryShow {
			a.Payload = []byte(`{"sheet":"AAAA BBBB\nCCCC DDDD\nEEEE FFFF\nGGGG HHHH","qr":"CBBR1XYZ"}`)
		} else if s.finish != "" {
			a.Error, s.finish = s.finish, ""
		} else {
			s.making = ""
		}
		s.mu.Unlock()
	case control.OpProcess:
		s.joins(m, a)
	case control.OpMute, control.OpUnmute, control.OpBug, control.OpBugAllow, control.OpBugCancel, control.OpDismiss:
		s.mu.Lock()
		s.asked = append(s.asked, *m)
		if m.Op == control.OpDismiss {
			s.status.Notices = slices.DeleteFunc(s.status.Notices, func(n control.Notice) bool { return n.ID == m.Value })
		}
		if m.Op == control.OpBug {
			a.Payload = s.bug
		}
		s.mu.Unlock()
	default:
		a.Error = "the stand-in service does not do " + m.Op
	}
	control.Write(c, a)
}

// findBrowser finds Chrome, Chromium or Edge: CBB_UI_BROWSER, else the
// usual places.
func findBrowser(t *testing.T) string {
	if p := os.Getenv("CBB_UI_BROWSER"); p != "" {
		return p
	}
	var places []string
	switch runtime.GOOS {
	case "windows":
		for _, env := range []string{"ProgramFiles", "ProgramFiles(x86)", "LocalAppData"} {
			if dir := os.Getenv(env); dir != "" {
				places = append(places, filepath.Join(dir, `Google\Chrome\Application\chrome.exe`), filepath.Join(dir, `Microsoft\Edge\Application\msedge.exe`))
			}
		}
	case "darwin":
		places = append(places, "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge")
	default:
		for _, name := range []string{"google-chrome", "google-chrome-stable", "chromium", "chromium-browser", "microsoft-edge"} {
			if p, err := exec.LookPath(name); err == nil {
				places = append(places, p)
			}
		}
		if m, _ := filepath.Glob("/opt/pw-browsers/chromium-*/chrome-linux*/chrome"); len(m) > 0 {
			places = append(places, m...)
		}
	}
	for _, p := range places {
		if st, err := os.Stat(p); err == nil && !st.IsDir() {
			return p
		}
	}
	if os.Getenv("CI") != "" {
		t.Fatal("no Chrome, Chromium or Edge for the window's tests; set CBB_UI_BROWSER")
	}
	t.Skip("no Chrome, Chromium or Edge; set CBB_UI_BROWSER to run the window's tests")
	return ""
}

// browserPolicies returns the browsers' policies on Windows, for a browser
// that does not listen: a policy can turn its remote debugging off.
func browserPolicies() string {
	if runtime.GOOS != "windows" {
		return ""
	}
	var b strings.Builder
	for _, key := range []string{`HKLM\SOFTWARE\Policies\Google\Chrome`, `HKCU\SOFTWARE\Policies\Google\Chrome`, `HKLM\SOFTWARE\Policies\Microsoft\Edge`} {
		out, err := exec.Command("reg", "query", key, "/s").CombinedOutput()
		fmt.Fprintf(&b, "\n%s: %v\n%s", key, err, out)
	}
	return b.String()
}

// cdpPage is one page of the browser, driven over the DevTools protocol.
type cdpPage struct {
	mu sync.Mutex
	c  *websocket.Conn
	id int
}

// startBrowser starts the browser headless and opens a page.
func startBrowser(t *testing.T, exe string) *cdpPage {
	ctx, cancel := context.WithCancel(context.Background())
	// The profile is not t.TempDir: the browser's helpers may still write
	// to it for a moment after it ends.
	profile, err := os.MkdirTemp("", "cbbui-browser")
	if err != nil {
		t.Fatal(err)
	}
	// No start-up work that waits on the network or the system, which a
	// test does not need: the component updater, background requests,
	// sync, the crash reporter and the system's password store.
	cmd := exec.CommandContext(ctx, exe, "--headless=new", "--no-sandbox", "--disable-gpu", "--no-first-run",
		"--no-default-browser-check", "--disable-background-networking", "--disable-component-update",
		"--disable-sync", "--disable-default-apps", "--disable-breakpad", "--password-store=basic",
		// Chrome on Windows logs nothing to stderr unless asked: its log
		// says why it would not listen.
		"--enable-logging=stderr",
		// Its detailed log, so that a start that gives no address (seen
		// rarely on Windows and Linux runners, 2026-11) shows where it stood.
		"--v=1",
		"--remote-debugging-port=0", "--user-data-dir="+profile, "about:blank")
	stderr, err := cmd.StderrPipe()
	if err != nil {
		t.Fatal(err)
	}
	if err := cmd.Start(); err != nil {
		t.Fatalf("starting %s: %v", exe, err)
	}
	// What the browser writes goes to the test's message if it gives no
	// address: the last lines, which say why.
	var (
		errMu   sync.Mutex
		errTail []string
	)
	found := make(chan string, 1)
	go func() {
		sc := bufio.NewScanner(stderr)
		for sc.Scan() {
			line := sc.Text()
			errMu.Lock()
			errTail = append(errTail, line)
			if len(errTail) > 200 {
				errTail = errTail[1:]
			}
			errMu.Unlock()
			if _, rest, ok := strings.Cut(line, "DevTools listening on "); ok {
				found <- rest
			}
		}
	}()
	// Wait closes the pipe, as before: the browser's helpers may keep it
	// open after the browser ended.
	done := make(chan struct{})
	var waitErr error
	go func() {
		waitErr = cmd.Wait()
		close(done)
	}()
	var page *cdpPage
	t.Cleanup(func() {
		if page != nil {
			page.do("Browser.close", nil, nil) // ends its helpers too
		}
		select {
		case <-done:
		case <-time.After(10 * time.Second):
			cancel()
			<-done
		}
		cancel()
		for range 20 {
			if os.RemoveAll(profile) == nil {
				break
			}
			time.Sleep(250 * time.Millisecond)
		}
	})
	// Edge started from an elevated console starts itself again without the
	// rights and ends, so its stderr never names the address; the profile's
	// DevToolsActivePort does in both cases.
	var host string
	started := time.Now()
	deadline := started.Add(30 * time.Second)
	for host == "" {
		select {
		case ws := <-found:
			host = strings.SplitN(strings.TrimPrefix(ws, "ws://"), "/", 2)[0]
		case <-time.After(200 * time.Millisecond):
			if b, err := os.ReadFile(filepath.Join(profile, "DevToolsActivePort")); err == nil {
				if port, _, _ := strings.Cut(string(b), "\n"); strings.TrimSpace(port) != "" {
					host = "127.0.0.1:" + strings.TrimSpace(port)
				}
			}
			if host == "" && time.Now().After(deadline) {
				state := "still runs"
				select {
				case <-done:
					state = fmt.Sprintf("ended: %v", waitErr)
				default:
				}
				errMu.Lock()
				tail := strings.Join(errTail, "\n")
				errMu.Unlock()
				t.Fatalf("%s gave no DevTools address in 30 s; it %s; what it wrote last:\n%s%s", exe, state, tail, browserPolicies())
			}
		}
	}
	logBrowserStart(t, exe, time.Since(started))
	req, _ := http.NewRequest(http.MethodPut, "http://"+host+"/json/new?about:blank", nil)
	resp, err := http.DefaultClient.Do(req)
	if err != nil {
		t.Fatal(err)
	}
	defer resp.Body.Close()
	var target struct {
		WebSocketDebuggerURL string `json:"webSocketDebuggerUrl"`
	}
	if err := json.NewDecoder(resp.Body).Decode(&target); err != nil || target.WebSocketDebuggerURL == "" {
		t.Fatalf("a new page: %v %+v", err, target)
	}
	c, _, err := websocket.Dial(ctx, target.WebSocketDebuggerURL, nil)
	if err != nil {
		t.Fatal(err)
	}
	c.SetReadLimit(64 << 20)
	page = &cdpPage{c: c}
	return page
}

// logBrowserStart notes how long the browser took to give its DevTools
// address, in the test's log and, in CI, in the job's summary, which a
// passing package's log does not reach: how close a start comes to the
// 30 seconds the test waits.
func logBrowserStart(t *testing.T, exe string, took time.Duration) {
	t.Logf("%s gave its DevTools address in %s", exe, took.Round(time.Millisecond))
	summary := os.Getenv("GITHUB_STEP_SUMMARY")
	if summary == "" {
		return
	}
	f, err := os.OpenFile(summary, os.O_APPEND|os.O_WRONLY, 0)
	if err != nil {
		t.Logf("the job's summary: %v", err)
		return
	}
	defer f.Close()
	fmt.Fprintf(f, "TestWindow: %s gave its DevTools address in %s\n", filepath.Base(exe), took.Round(time.Millisecond))
}

// call sends one DevTools command and decodes its result into out.
func (p *cdpPage) call(t *testing.T, method string, params any, out any) {
	t.Helper()
	if err := p.do(method, params, out); err != nil {
		t.Fatalf("%s: %v", method, err)
	}
}

func (p *cdpPage) do(method string, params any, out any) error {
	p.mu.Lock()
	defer p.mu.Unlock()
	ctx, cancel := context.WithTimeout(context.Background(), 30*time.Second)
	defer cancel()
	p.id++
	msg, _ := json.Marshal(map[string]any{"id": p.id, "method": method, "params": params})
	if err := p.c.Write(ctx, websocket.MessageText, msg); err != nil {
		return err
	}
	for {
		_, data, err := p.c.Read(ctx)
		if err != nil {
			return err
		}
		var r struct {
			ID     int             `json:"id"`
			Result json.RawMessage `json:"result"`
			Error  *struct {
				Message string `json:"message"`
			} `json:"error"`
		}
		if json.Unmarshal(data, &r) != nil || r.ID != p.id {
			continue // an event
		}
		if r.Error != nil {
			return errors.New(r.Error.Message)
		}
		if out != nil {
			return json.Unmarshal(r.Result, out)
		}
		return nil
	}
}

// eval evaluates the expression after pageHelpers, waiting for a promise,
// and decodes its value.
func (p *cdpPage) eval(js string, out any) error {
	var r struct {
		Result struct {
			Value json.RawMessage `json:"value"`
		} `json:"result"`
		Exception *struct {
			Text      string `json:"text"`
			Exception struct {
				Description string `json:"description"`
			} `json:"exception"`
		} `json:"exceptionDetails"`
	}
	if err := p.do("Runtime.evaluate", map[string]any{"expression": pageHelpers + js, "awaitPromise": true, "returnByValue": true}, &r); err != nil {
		return err
	}
	if r.Exception != nil {
		return fmt.Errorf("%s %s", r.Exception.Text, r.Exception.Exception.Description)
	}
	if out != nil && len(r.Result.Value) > 0 {
		return json.Unmarshal(r.Result.Value, out)
	}
	return nil
}
