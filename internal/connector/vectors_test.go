// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package connector

import (
	"bytes"
	"context"
	"errors"
	"image"
	"image/color"
	"image/gif"
	"image/png"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"testing"
	"time"

	"github.com/HunterEwok/cbb/internal/clip"
	"github.com/HunterEwok/cbb/internal/control"
	"github.com/HunterEwok/cbb/internal/vectortest"
)

// repeated is a text of the examples: Text, Times over, so that a long one
// stays short in the file.
type repeated struct {
	Text  vectortest.Raw `json:"text"`
	Times int            `json:"times"`
}

func (r repeated) String() string { return strings.Repeat(string(r.Text), r.Times) }

// TestConnectorVectors checks testdata/agent/connector.json: what the agent
// tells the service of a copy, how it puts a text in, which windows show
// another computer, where it saves a file and how it offers an image.
func TestConnectorVectors(t *testing.T) {
	vectortest.Check(t, "connector.json", map[string]any{
		"report":      reportVectors(),
		"put_in":      putInVectors(t),
		"remote_app":  remoteAppVectors(),
		"free_name":   freeNameVectors(t),
		"image_forms": imageFormsVectors(t),
	})
}

type reportVector struct {
	Op     string   `json:"op"`
	Text   repeated `json:"text"`
	Secret bool     `json:"secret"`
	Remote bool     `json:"remote"`
	// Want is the message's header without its payload, which is the text;
	// null where nothing goes to the service.
	Want *reported `json:"want"`
}

type reported struct {
	Op   string `json:"op"`
	Kind string `json:"kind"`
	Via  string `json:"via"`
}

func reportVectors() []reportVector {
	var v []reportVector
	for _, op := range []string{control.OpCopied, control.OpClipboard} {
		for _, text := range []repeated{
			{vectortest.Raw("x"), 1},
			{vectortest.Raw(""), 1},
			{vectortest.Raw(" \n"), 1},
			{vectortest.Raw("a\x00b"), 1},
			{vectortest.Raw("x"), clip.MaxText},
			{vectortest.Raw("x"), clip.MaxText + 1},
			{vectortest.Raw("\xff\xfe"), 1},
			{vectortest.Raw("\xed\xa0\x80"), 1},
		} {
			for _, flags := range [][2]bool{{false, false}, {true, false}, {false, true}, {true, true}} {
				c := reportVector{Op: op, Text: text, Secret: flags[0], Remote: flags[1]}
				if m := report(op, Item{Text: text.String(), Secret: c.Secret, Remote: c.Remote}); m != nil {
					c.Want = &reported{m.Op, m.Kind, m.Via}
				}
				v = append(v, c)
			}
		}
	}
	return v
}

// A putInVector is a text that goes where the focus is: what the desktop
// can do, and which ways the agent took.
type putInVector struct {
	Name   string   `json:"name"`
	Text   repeated `json:"text"`
	Method string   `json:"method"`
	Secret bool     `json:"secret"`
	// EnterAllowed is the session's user's consent to Enter.
	EnterAllowed bool `json:"enter_allowed"`
	// Types, Remote and Field: the desktop types, the window with the focus
	// shows another computer, something reads the focused field.
	Types  bool       `json:"types"`
	Remote bool       `json:"remote"`
	Field  *fieldCase `json:"field"`
	// PasteFails is how the paste goes wrong: "", "error" or "refusal".
	PasteFails string `json:"paste_fails"`

	Want putInWant `json:"want"`
}

type fieldCase struct {
	Ok     bool `json:"ok"`
	Secure bool `json:"secure"`
	Takes  bool `json:"takes"`
}

type putInWant struct {
	Did []string `json:"did"`
	// Result is "", "error" or "refused", with the refusal's reason and why.
	Result string `json:"result"`
	Reason string `json:"reason"`
	Why    string `json:"why"`
	// Read: the field's text was asked for.
	Read bool `json:"read"`
}

func putInVectors(t *testing.T) []putInVector {
	old := FieldWait
	FieldWait = 20 * time.Millisecond
	t.Cleanup(func() { FieldWait = old })
	hi, lines := repeated{vectortest.Raw("hi"), 1}, repeated{vectortest.Raw("a\nb"), 1}
	longest, long := repeated{vectortest.Raw("x"), MaxTypedFallback}, repeated{vectortest.Raw("x"), MaxTypedFallback + 1}
	takes, ignores := &fieldCase{Ok: true, Takes: true}, &fieldCase{Ok: true}
	v := []putInVector{
		{Name: "a field that takes the paste", Field: takes, Types: true},
		{Name: "a field that took no paste", Field: ignores, Types: true},
		{Name: "no field to read", Types: true},
		{Name: "a field that cannot be read", Field: &fieldCase{}, Types: true},
		{Name: "a password field", Field: &fieldCase{Ok: true, Secure: true}, Types: true},
		{Name: "a secret", Field: ignores, Types: true, Secret: true},
		{Name: "a secret whose paste fails", Field: ignores, Types: true, Secret: true, PasteFails: "error"},
		{Name: "a secret whose paste is refused", Types: true, Secret: true, PasteFails: "refusal"},
		{Name: "a secret whose paste fails where nothing types", Secret: true, PasteFails: "error"},
		{Name: "a secret with lines whose paste fails", Text: lines, Types: true, Secret: true, PasteFails: "error"},
		{Name: "a long secret whose paste fails", Text: long, Types: true, Secret: true, PasteFails: "error"},
		{Name: "a paste that fails", Field: ignores, Types: true, PasteFails: "error"},
		{Name: "a paste that is refused", Field: ignores, Types: true, PasteFails: "refusal"},
		{Name: "typing asked for", Field: takes, Types: true, Method: "type"},
		{Name: "typing asked for where nothing types", Field: takes, Method: "type"},
		{Name: "typing lines asked for", Text: lines, Types: true, Method: "type"},
		{Name: "typing a long text asked for", Text: long, Types: true, Method: "type"},
		{Name: "a remote screen", Field: takes, Types: true, Remote: true},
		{Name: "a remote screen and a secret", Field: takes, Types: true, Remote: true, Secret: true},
		{Name: "a remote screen where nothing types", Field: takes, Remote: true},
		{Name: "a remote screen and the longest typed text", Text: longest, Field: takes, Types: true, Remote: true},
		{Name: "a remote screen and a long text", Text: long, Field: takes, Types: true, Remote: true},
		{Name: "a remote screen and lines without Enter", Text: lines, Field: takes, Types: true, Remote: true},
		{Name: "a remote screen and lines with Enter", Text: lines, Field: takes, Types: true, Remote: true, EnterAllowed: true},
		{Name: "the longest typed text", Text: longest, Field: ignores, Types: true},
		{Name: "a long text", Text: long, Field: ignores, Types: true},
		{Name: "a desktop that does not type", Field: ignores},
		{Name: "lines without Enter", Text: lines, Field: ignores, Types: true},
		{Name: "lines with Enter", Text: lines, Field: ignores, Types: true, EnterAllowed: true},
		{Name: "a carriage return without Enter", Text: repeated{vectortest.Raw("a\r"), 1}, Field: ignores, Types: true},
		{Name: "long lines without Enter", Text: repeated{vectortest.Raw("x\n"), MaxTypedFallback}, Field: ignores, Types: true},
	}
	for i := range v {
		c := &v[i]
		if c.Method == "" {
			c.Method = "paste"
		}
		if c.Text.Times == 0 {
			c.Text = hi
		}
		c.Want = c.run()
	}
	return v
}

// run puts the example's text in and says what happened.
func (c *putInVector) run() putInWant {
	f := &field{}
	if c.Field != nil {
		*f = field{ok: c.Field.Ok, secure: c.Field.Secure, takes: c.Field.Takes}
	}
	w, did := ways(f, c.Types)
	if c.Field == nil {
		w.Field = nil
	}
	w.Remote = func() bool { return c.Remote }
	if paste := w.Paste; c.PasteFails != "" {
		w.Paste = func() error {
			_ = paste()
			if c.PasteFails == "refusal" {
				return &Refusal{Reason: "locked", Why: WhyLocked}
			}
			return errors.New("no clipboard")
		}
	}
	err := PutIn(WithEnterAllowed(context.Background(), c.EnterAllowed), w, c.Text.String(), c.Method, c.Secret)
	want := putInWant{Did: *did, Read: f.reads > 0}
	var r *Refusal
	switch {
	case errors.As(err, &r):
		want.Result, want.Reason, want.Why = "refused", r.Reason, r.Why
	case err != nil:
		want.Result = "error"
	}
	if want.Did == nil {
		want.Did = []string{}
	}
	return want
}

type remoteAppVector struct {
	Name string `json:"name"`
	Want bool   `json:"want"`
}

func remoteAppVectors() []remoteAppVector {
	names := []string{
		`C:\Windows\System32\mstsc.exe`, "VirtualBoxVM", "org.remmina.Remmina", "/usr/bin/remote-viewer",
		`C:\Windows\notepad.exe`, "firefox", "", "/", "/usr/bin/", "REMMINA", "remmina ", "remmina2", "mstsc",
		"remmina/", `C:/mixed\qemu-system-x86_64w.exe`, "org.gnome.Boxes", "virt-manager",
	}
	all := make([]string, 0, len(remoteApps))
	for name := range remoteApps {
		all = append(all, name)
	}
	slices.Sort(all)
	var v []remoteAppVector
	for _, name := range append(names, all...) {
		v = append(v, remoteAppVector{name, RemoteApp(name)})
	}
	return v
}

// A freeNameVector saves files under Name in one folder after another: each
// takes the name Want and stays there for the next.
type freeNameVector struct {
	Name string `json:"name"`
	Want string `json:"want"`
}

func freeNameVectors(t *testing.T) []freeNameVector {
	dir := t.TempDir()
	var v []freeNameVector
	for _, name := range []string{
		".profile", ".profile", "a.tar.gz", "a.tar.gz", "a.tar.gz", "b", "b", "b", "b (2)", "b (2)",
		"dot.", "dot.", "..x", "..x", "αρχείο.txt", "αρχείο.txt", "photo.png", "photo.png", "photo (2).png",
	} {
		at, err := freeName(dir, name)
		if err != nil || filepath.Dir(at) != dir {
			t.Fatalf("%s goes to %s, %v", name, at, err)
		}
		if err := os.WriteFile(at, nil, 0o600); err != nil {
			t.Fatal(err)
		}
		v = append(v, freeNameVector{name, filepath.Base(at)})
	}
	return v
}

type imageFormsVector struct {
	Name string `json:"name"`
	Type string `json:"type"`
	Data []byte `json:"data"`
	// Forms are the types offered, the best first. The first is Data as it
	// came; Frame is what a PNG beside it shows.
	Forms []string `json:"forms"`
	Frame *pixels  `json:"frame"`
}

// pixels is a picture: RGBA, not premultiplied, row by row.
type pixels struct {
	Width  int    `json:"width"`
	Height int    `json:"height"`
	RGBA   []byte `json:"rgba"`
}

func imageFormsVectors(t *testing.T) []imageFormsVector {
	colors := color.Palette{color.Black, color.White, color.RGBA{200, 30, 60, 255}, color.RGBA{}}
	picture := func(r image.Rectangle, at func(x, y int) uint8) *image.Paletted {
		p := image.NewPaletted(r, colors)
		for y := r.Min.Y; y < r.Max.Y; y++ {
			for x := r.Min.X; x < r.Max.X; x++ {
				p.SetColorIndex(x, y, at(x, y))
			}
		}
		return p
	}
	encoded := func(g *gif.GIF) []byte {
		var b bytes.Buffer
		if err := gif.EncodeAll(&b, g); err != nil {
			t.Fatal(err)
		}
		return b.Bytes()
	}
	first := picture(image.Rect(0, 0, 3, 2), func(x, y int) uint8 { return uint8((x + y) % 3) })
	second := picture(image.Rect(0, 0, 3, 2), func(int, int) uint8 { return 1 })
	still := encoded(&gif.GIF{Image: []*image.Paletted{first}, Delay: []int{0}})
	animated := encoded(&gif.GIF{Image: []*image.Paletted{first, second}, Delay: []int{10, 10}})
	clear := encoded(&gif.GIF{Image: []*image.Paletted{picture(image.Rect(0, 0, 2, 2), func(x, _ int) uint8 { return uint8(3 - x) })}, Delay: []int{0}})
	part := encoded(&gif.GIF{
		Image:  []*image.Paletted{picture(image.Rect(1, 1, 3, 3), func(x, _ int) uint8 { return uint8(x) })},
		Delay:  []int{0},
		Config: image.Config{ColorModel: colors, Width: 4, Height: 4},
	})
	huge := bytes.Clone(still) // says 65 535 by 65 535 in its header
	copy(huge[6:], "\xff\xff\xff\xff")
	v := []imageFormsVector{
		{Name: "a PNG", Type: clip.TypePNG, Data: []byte("png")},
		{Name: "a JPEG", Type: clip.TypeJPEG, Data: []byte("jpeg")},
		{Name: "a GIF of one frame", Type: clip.TypeGIF, Data: still},
		{Name: "an animated GIF", Type: clip.TypeGIF, Data: animated},
		{Name: "a GIF with a transparent color", Type: clip.TypeGIF, Data: clear},
		{Name: "a GIF whose first frame fills a part of it", Type: clip.TypeGIF, Data: part},
		{Name: "a GIF that ends after its first frame", Type: clip.TypeGIF, Data: animated[:len(animated)-1]},
		{Name: "a GIF cut in its first frame", Type: clip.TypeGIF, Data: still[:len(still)-6]},
		{Name: "a GIF that is only a header", Type: clip.TypeGIF, Data: []byte("GIF89a")},
		{Name: "no GIF at all", Type: clip.TypeGIF, Data: []byte("png")},
		{Name: "a GIF that says it is larger than 8K by 4K", Type: clip.TypeGIF, Data: huge},
	}
	for i := range v {
		c := &v[i]
		forms, order := ImageForms(Image{Type: c.Type, Data: c.Data})
		c.Forms = order
		if !bytes.Equal(forms[c.Type], c.Data) {
			t.Errorf("%s is offered changed", c.Name)
		}
		data, ok := forms[clip.TypePNG]
		if !ok || c.Type == clip.TypePNG {
			continue
		}
		img, err := png.Decode(bytes.NewReader(data))
		if err != nil {
			t.Fatalf("%s: %v", c.Name, err)
		}
		b := img.Bounds()
		p := &pixels{Width: b.Dx(), Height: b.Dy()}
		for y := b.Min.Y; y < b.Max.Y; y++ {
			for x := b.Min.X; x < b.Max.X; x++ {
				n := color.NRGBAModel.Convert(img.At(x, y)).(color.NRGBA)
				p.RGBA = append(p.RGBA, n.R, n.G, n.B, n.A)
			}
		}
		c.Frame = p
	}
	return v
}
