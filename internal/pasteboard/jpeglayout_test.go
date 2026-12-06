// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package pasteboard

import (
	"encoding/binary"
	"slices"
	"testing"
)

// sof is a baseline frame header (ITU-T T.81, B.2.2) of h by w with the
// components' sampling factors hv.
func sof(marker byte, h, w uint16, hv ...byte) []byte {
	seg := binary.BigEndian.AppendUint16(binary.BigEndian.AppendUint16([]byte{8}, h), w)
	seg = append(seg, 0)
	for _, f := range hv {
		seg[5]++
		seg = append(seg, seg[5], f, 0)
	}
	// The length counts itself, the six bytes before the components and
	// three bytes for each.
	n := 2 + 6 + 3*uint16(seg[5])
	return append(binary.BigEndian.AppendUint16([]byte{0xFF, marker}, n), seg...)
}

// TestReadJPEGLayoutMarkers checks the reading of the markers before the
// frame header against ITU-T T.81, B.1.1: fill bytes before a marker,
// markers without a length (TEM and RSTn), and the frame's fields; and
// that any break in that structure refuses the JPEG.
func TestReadJPEGLayoutMarkers(t *testing.T) {
	soi := []byte{0xFF, 0xD8}
	cat := func(parts ...[]byte) []byte { return slices.Concat(parts...) }
	app0 := []byte{0xFF, 0xE0, 0, 4, 'J', 'F'}
	ok := cat(soi, []byte{0xFF, 0xFF, 0x01, 0xFF, 0xD3}, app0, sof(0xC0, 480, 640, 0x22, 0x11, 0x11))
	l, err := readJPEGLayout(ok)
	if err != nil || l.progressive || l.width != 640 || l.height != 480 || !slices.Equal(l.comps, []jpegComp{{2, 2}, {1, 1}, {1, 1}}) {
		t.Errorf("fill bytes, TEM, RST3 and APP0 before SOF0: %+v, %v", l, err)
	}
	if l, err := readJPEGLayout(cat(soi, sof(0xC2, 1, 1, 0x11))); err != nil || !l.progressive || len(l.comps) != 1 {
		t.Errorf("a progressive grey frame: %+v, %v", l, err)
	}
	for name, data := range map[string][]byte{
		"no SOI":                   {0xFF, 0xD9},
		"a byte that is no marker": cat(soi, []byte{0x00, 0xC0}),
		"a marker with no length":  cat(soi, []byte{0xFF, 0xE0, 0}),
		"a length below 2":         cat(soi, []byte{0xFF, 0xE0, 0, 1}),
		"a length past the end":    cat(soi, []byte{0xFF, 0xE0, 0, 9, 0}),
		"a frame too short":        cat(soi, []byte{0xFF, 0xC0, 0, 5, 8, 0, 1}),
		"two components":           cat(soi, sof(0xC0, 1, 1, 0x11, 0x11)),
		"components cut off":       cat(soi, []byte{0xFF, 0xC0, 0, 11, 8, 0, 1, 0, 1, 3, 1, 0x11, 0}),
		"a sampling factor of 0":   cat(soi, sof(0xC0, 1, 1, 0x01)),
		"a sampling factor of 5":   cat(soi, sof(0xC0, 1, 1, 0x51)),
		"the end before a frame":   cat(soi, []byte{0xFF, 0xD9}),
	} {
		if l, err := readJPEGLayout(data); err == nil {
			t.Errorf("%s: read %+v", name, l)
		}
	}
}

// TestJPEGUsualLayout checks which chroma subsamplings image/jpeg keeps
// as an image.YCbCr of their own: 4:4:4, 4:4:0, 4:2:2, 4:2:0, 4:1:1 and
// 4:1:0, and no other.
func TestJPEGUsualLayout(t *testing.T) {
	c := func(y, ch jpegComp) []jpegComp { return []jpegComp{y, ch, ch} }
	for _, k := range []struct {
		comps []jpegComp
		want  bool
	}{
		{c(jpegComp{1, 1}, jpegComp{1, 1}), true},
		{c(jpegComp{2, 2}, jpegComp{1, 1}), true},
		{c(jpegComp{4, 2}, jpegComp{1, 1}), true},
		{c(jpegComp{3, 1}, jpegComp{1, 1}), false},
		{c(jpegComp{4, 4}, jpegComp{1, 1}), false},
		{c(jpegComp{3, 2}, jpegComp{2, 1}), false},
		{[]jpegComp{{2, 2}, {1, 1}, {2, 1}}, false},
	} {
		maxH, maxV := 0, 0
		for _, x := range k.comps {
			maxH, maxV = max(maxH, x.h), max(maxV, x.v)
		}
		if got := jpegUsualLayout(k.comps, maxH, maxV); got != k.want {
			t.Errorf("%v: %v, want %v", k.comps, got, k.want)
		}
	}
}
