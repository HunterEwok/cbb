// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//go:build linux || freebsd

package desktop

import (
	"encoding/binary"
	"io"
	"net"
	"os"
	"path/filepath"
	"testing"

	"golang.org/x/sys/unix"

	"github.com/HunterEwok/cbb/internal/vectortest"
	"github.com/HunterEwok/cbb/internal/wl"
)

// TestDesktopVectors checks testdata/agent/desktop.json: how the agent
// reads and writes a clipboard's files and formatted text, and by which
// keysyms and keymaps it types.
func TestDesktopVectors(t *testing.T) {
	type raw = vectortest.Raw
	type pathsVector struct {
		Type string `json:"type"`
		Data raw    `json:"data"`
		Want []raw  `json:"want"`
	}
	var paths []pathsVector
	for _, c := range []struct{ typ, data string }{
		{uriListType, ""},
		{uriListType, "file:///home/u/a%20b.txt\r\n# a comment\r\nfile://localhost/etc/hosts\r\n"},
		{uriListType, "https://example.com/\r\nfile://other-host/etc/passwd\r\nfile:relative\r\n"},
		{uriListType, "file:///tmp/../etc/./hosts"},
		{uriListType, "file:///a\nfile:///b\n\n  file:///c  \n"},
		{uriListType, "file:///bad%zz\r\nfile:///good\r\n"},
		{uriListType, "file:///cut%2\r\nfile:///good\r\n"},
		{uriListType, "FILE:///upper\r\n"},
		{uriListType, "file://localhost:80/port\r\nfile://[::1]/six\r\n"},
		{uriListType, "file:/one\r\nfile://\r\nfile:///\r\nfile:\r\n"},
		{uriListType, "file:////two//slashes/\r\n"},
		{uriListType, "file:///q?x=1\r\nfile:///f#part\r\nfile:///e%3Fx%23y\r\n"},
		{uriListType, "file:///%D1%84%D0%B0%D0%B9%D0%BB.txt\r\nfile:///файл.txt\r\n"},
		{uriListType, "file:///latin%E9\r\n"},
		{uriListType, "file:///plus+plus\r\nfile:///semi;colon,and:more\r\n"},
		{uriListType, "file:///new%0Aline\r\n"},
		{uriListType, "file:///space in it\r\n"},
		{uriListType, "file:///../../above\r\n"},
		{uriListType, "/plain/path\r\n"},
		{uriListType, "copy\r\nfile:///x\r\n"},
		{gnomeFilesType, ""},
		{gnomeFilesType, "copy"},
		{gnomeFilesType, "copy\nfile:///tmp/x\nfile:///tmp/y"},
		{gnomeFilesType, "cut\nfile:///tmp/x"},
		{gnomeFilesType, "file:///lost\nfile:///kept"},
		{gnomeFilesType, "copy\r\nfile:///tmp/x\r\n\x00"},
	} {
		paths = append(paths, pathsVector{c.typ, raw(c.data), vectortest.Raws(filePaths(c.typ, []byte(c.data)))})
	}

	type dataVector struct {
		Paths []raw          `json:"paths"`
		Key   string         `json:"key"`
		Want  map[string]raw `json:"want"`
	}
	var data []dataVector
	for _, c := range []struct {
		paths []string
		key   string
	}{
		{[]string{"/home/u/a b.txt", "/tmp/50%"}, "key"},
		{[]string{"/one"}, ""},
		{[]string{"/q?x", "/h#y", "/semi;comma,colon:at@eq=and&plus+dollar$"}, ""},
		{[]string{"/файл", "/it's \"quoted\"", "/[brackets]{braces}|pipe\\back^hat`tick<lt>gt", "/star*bang!(round)~tilde"}, ""},
		{[]string{"/latin\xe9", "/new\nline", "/tab\tand\x7f"}, ""},
		{[]string{"//two", "/dir/"}, ""},
	} {
		v := dataVector{Paths: vectortest.Raws(c.paths), Key: c.key, Want: map[string]raw{}}
		for typ, b := range fileData(c.paths, c.key) {
			v.Want[typ] = raw(b)
		}
		data = append(data, v)
	}

	type htmlVector struct {
		Data raw `json:"data"`
		Want raw `json:"want"`
	}
	var html []htmlVector
	for _, s := range []string{
		"",
		"<b>hi</b>",
		"\xef\xbb\xbf<b>hi</b>\x00",
		"<b>nul\x00inside</b>\x00\x00",
		"\xff\xfe<\x00b\x00>\x00\xe9\x00\x00\x00",
		"\xfe\xff\x00<\x00i\x00>",
		"\xff\xfe",
		"\xff\xfe<\x00b",
		"\xff\xfe\x3d\xd8\x00\xde",
		"\xff\xfe\x3d\xd8<\x00",
		"\xff\xfe\xff\xfe<\x00",
		"\xef\xbb\xbf\xef\xbb\xbfx",
		"caf\xe9",
	} {
		html = append(html, htmlVector{raw(s), raw(htmlText([]byte(s)))})
	}

	type symVector struct {
		Char string `json:"char"`
		Name string `json:"name"`
		Sym  uint32 `json:"sym"`
	}
	var syms []symVector
	for _, r := range "\n\t a~\u00a0é\u00ffĀα€я中\u200d😀\U0010ffff" {
		syms = append(syms, symVector{string(r), keysymName(r), uint32(runeKeysym(r))})
	}

	type keymapVector struct {
		Syms []string `json:"syms"`
		Want string   `json:"want"`
	}
	keymaps := []keymapVector{}
	for _, s := range [][]string{{"Insert"}, {"U0068", "U0069", "Return"}} {
		keymaps = append(keymaps, keymapVector{s, sentKeymap(t, s)})
	}

	vectortest.Check(t, "desktop.json", map[string]any{
		"file_paths": paths, "file_data": data, "html_text": html, "keysyms": syms, "keymap": keymaps,
	})
}

// sentKeymap is the keymap that a compositor gets for syms, without the NUL
// after it.
func sentKeymap(t *testing.T, syms []string) string {
	t.Helper()
	socket := filepath.Join(t.TempDir(), "wl")
	ln, err := net.ListenUnix("unix", &net.UnixAddr{Name: socket, Net: "unix"})
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = ln.Close() }()
	t.Setenv("WAYLAND_DISPLAY", socket)
	d, err := wl.Connect()
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = d.Close() }()
	c, err := ln.AcceptUnix()
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = c.Close() }()
	w := &Wayland{d: d}
	w.inj.vk = d.NewID(nil)
	// Nothing answers the sync after the keymap, so setKeymap ends with an
	// error, later than this test needs it.
	go func() { _ = w.setKeymap(syms) }()
	// wl_proxy header, the format and the size; the descriptor beside them.
	msg, oob := make([]byte, 16), make([]byte, unix.CmsgSpace(4))
	n, oobn, _, _, err := c.ReadMsgUnix(msg, oob)
	if err != nil || n != len(msg) {
		t.Fatalf("reading the keymap request: %d bytes, %v", n, err)
	}
	control, err := unix.ParseSocketControlMessage(oob[:oobn])
	if err != nil || len(control) != 1 {
		t.Fatalf("the keymap came with %d control messages, %v", len(control), err)
	}
	fds, err := unix.ParseUnixRights(&control[0])
	if err != nil || len(fds) != 1 {
		t.Fatalf("the keymap came with %d descriptors, %v", len(fds), err)
	}
	f := os.NewFile(uintptr(fds[0]), "keymap") //nolint:gosec // G115: a descriptor is never negative
	defer func() { _ = f.Close() }()
	size := binary.NativeEndian.Uint32(msg[12:])
	b, err := io.ReadAll(io.NewSectionReader(f, 0, int64(size)+1))
	if err != nil || len(b) != int(size) || b[size-1] != 0 {
		t.Fatalf("the keymap is %d bytes of %d and must end with a NUL: %v", len(b), size, err)
	}
	return string(b[:size-1])
}
