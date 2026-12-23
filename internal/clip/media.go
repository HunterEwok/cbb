// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package clip

import (
	"errors"
	"fmt"
	"strings"
	"unicode/utf8"
)

// Images and files (design.md, "Images and files"; docs/protocol.md,
// section 1). A media event carries a manifest instead of the
// bytes: each part's type or path, size and SHA-256. The manifest is small,
// so it travels in events and hellos like a text and the sync model applies
// unchanged; the members that want the content fetch it by its hashes.

const (
	// MaxMedia is the largest copy, all its parts together, that the group
	// carries; each device sets a lower limit of its own.
	MaxMedia = 1 << 30
	// MaxParts bounds the parts of a manifest: a copied folder keeps its
	// tree up to this many entries.
	MaxParts = 10000
	// MaxPaths bounds the bytes of all the paths of a manifest, so that a
	// media event stays far below the frame limit.
	MaxPaths = 2 << 20
	// MaxPath and MaxName bound one path and each name in it: 255
	// characters of three bytes each in a name. A name past what the
	// receiver's file system takes is shortened when it is saved.
	MaxPath = 16 << 10
	MaxName = 765
	// MaxAltText is the largest plain-text alternative of a media event.
	MaxAltText = 256 << 10
)

// The types of clipboard data that media events carry.
const (
	TypePNG  = "image/png"
	TypeJPEG = "image/jpeg"
	TypeGIF  = "image/gif" // an animated image: a receiver offers its first frame as PNG too
	TypeHTML = "text/html"
)

// CheckPath checks a path of a manifest: names joined by "/", each a
// clean name (CheckName), at most MaxPath bytes as a receiver writes it
// (SavePath).
func CheckPath(path string) error {
	if path == "" || len(path) > MaxPath || len(SavePath(path)) > MaxPath {
		return fmt.Errorf("clip: a path of %d bytes as a receiver writes it", len(SavePath(path)))
	}
	for name := range strings.SplitSeq(path, "/") {
		if err := CheckName(name); err != nil {
			return fmt.Errorf("%w in %q", err, path)
		}
	}
	return nil
}

// CheckName checks one name of a path: valid UTF-8 of 1 to MaxName bytes,
// as the receiver writes it too (SaveName), not "." or "..", without control characters, path separators or the
// characters Windows does not allow, and not a name Windows reserves, so
// that a received copy lands where the receiver puts it on every system.
func CheckName(name string) error {
	switch {
	case name == "" || len(name) > MaxName || len(SaveName(name)) > MaxName:
		return fmt.Errorf("clip: a name of %d bytes as a receiver writes it", len(SaveName(name)))
	case name == "." || name == "..":
		return fmt.Errorf("clip: the name %q", name)
	case !utf8.ValidString(name):
		return errors.New("clip: a name is not valid UTF-8")
	case strings.ContainsAny(name, `/\:*?"<>|`):
		return fmt.Errorf("clip: the name %q has a character Windows does not allow", name)
	case strings.HasSuffix(name, ".") || strings.HasSuffix(name, " "):
		return fmt.Errorf("clip: the name %q ends in a dot or a space", name)
	case reserved(name):
		return fmt.Errorf("clip: %q is a name Windows reserves", name)
	}
	for _, r := range name {
		if r < ' ' || r == 0x7f || (r >= 0x80 && r < 0xa0) {
			return fmt.Errorf("clip: the name %q has a control character", name)
		}
	}
	return nil
}

// reserved reports whether name, before its first dot, is a device name of
// Windows that a manifest may not hold: CON, PRN, AUX, NUL, COM1 to COM9
// and LPT1 to LPT9, in any case of ASCII letters. Windows reserves more
// (device); those a receiver takes and renames, as members of earlier
// versions send them.
func reserved(name string) bool {
	base, _, _ := strings.Cut(name, ".")
	switch base = upperASCII(base); base {
	case "CON", "PRN", "AUX", "NUL":
		return true
	}
	return len(base) == 4 && (strings.HasPrefix(base, "COM") || strings.HasPrefix(base, "LPT")) && base[3] >= '1' && base[3] <= '9'
}

// device reports whether name is a device name of Windows: before its
// first dot, and without the spaces that end that part, one of CON, PRN,
// AUX, NUL, CONIN$, CONOUT$, or COM or LPT followed by one digit 0 to 9 or
// one of the superscripts ¹, ² and ³, in any case of ASCII letters.
func device(name string) bool {
	base, _, _ := strings.Cut(name, ".")
	switch base = upperASCII(strings.TrimRight(base, " ")); base {
	case "CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$":
		return true
	}
	if !strings.HasPrefix(base, "COM") && !strings.HasPrefix(base, "LPT") {
		return false
	}
	switch base[3:] {
	case "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "\u00b9", "\u00b2", "\u00b3":
		return true
	}
	return false
}

// upperASCII returns s with its ASCII letters in upper case and every
// other character as it is, as every implementation compares the names.
func upperASCII(s string) string {
	b := []byte(s)
	for i, c := range b {
		if c >= 'a' && c <= 'z' {
			b[i] = c - 'a' + 'A'
		}
	}
	return string(b)
}

// SaveName is the name under which a receiver writes a name that
// CheckName took: a device name of Windows (device) gets "_" after its
// base, as CleanName gives it, and any other name stays as it is.
func SaveName(name string) string {
	if !device(name) {
		return name
	}
	return withUnderscore(name)
}

// SavePath is SaveName for each name of a path.
func SavePath(path string) string {
	names := strings.Split(path, "/")
	for i, n := range names {
		names[i] = SaveName(n)
	}
	return strings.Join(names, "/")
}

// CleanName makes a name that CheckName takes out of one a system gave,
// such as a file's: the characters it does not allow become "_", a
// device name of Windows (device) gets "_" after its base and one that ends in a dot or a
// space gets "_" after it.
func CleanName(name string) string {
	name = strings.ToValidUTF8(name, "_")
	var b strings.Builder
	for _, r := range name {
		if r < ' ' || r == 0x7f || (r >= 0x80 && r < 0xa0) || strings.ContainsRune(`/\:*?"<>|`, r) {
			r = '_'
		}
		b.WriteRune(r)
	}
	// What the fixes below add can take the name past MaxName, so the
	// name loses characters at its end until the fixed name fits.
	for name = b.String(); ; {
		if name == "" || name == "." || name == ".." {
			return "_"
		}
		if fixed := fixName(name); len(fixed) <= MaxName {
			return fixed
		}
		_, n := utf8.DecodeLastRuneInString(name)
		name = name[:len(name)-n]
	}
}

// fixName gives a device name of Windows "_" after its base and one that
// ends in a dot or a space "_" after it.
func fixName(name string) string {
	if device(name) {
		name = withUnderscore(name)
	}
	if strings.HasSuffix(name, ".") || strings.HasSuffix(name, " ") {
		name += "_"
	}
	return name
}

// withUnderscore puts "_" after a name's base, the part before its first
// dot: CON.txt becomes CON_.txt, as Windows reserves the base with any
// extension.
func withUnderscore(name string) string {
	base, ext, dot := strings.Cut(name, ".")
	name = base + "_"
	if dot {
		name += "." + ext
	}
	return name
}
