// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"errors"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"
	"time"
)

// A device's log as it stands after a neighbour that was held up for five
// seconds: three copies were answered late, and nobody had two of them when the
// device gave up waiting.
const heldNeighbour = `2027-01-01T10:00:04.1Z cbb: 593be491 did not answer copy 0a000001
2027-01-01T10:00:04.1Z cbb: 593be491 did not answer copy 0a000002
2027-01-01T10:00:04.2Z cbb: no other device said in time that it has copy 0a000002, and no mailbox has it
2027-01-01T10:00:06.9Z cbb: 593be491 did not answer copy 0a000003
2027-01-01T10:00:06.9Z cbb: no other device said in time that it has copy 0a000003, and no mailbox has it
2027-01-01T10:00:07.2Z cbb: 593be491 answered copy 0a000001, later than this device waits
2027-01-01T10:00:07.2Z cbb: 593be491 answered copy 0a000002, later than this device waits
2027-01-01T10:00:07.2Z cbb: 593be491 answered copy 0a000003, later than this device waits
`

func TestCopiesLost(t *testing.T) {
	const silent, late = "cbb: 593be491 did not answer copy 0b000001\n", "cbb: 593be491 answered copy 0b000001, later than this device waits\n"
	nobody := "cbb: " + notTaken + "0b000001, and no mailbox has it\n"
	for name, c := range map[string]struct {
		log        string
		lost, late int
	}{
		"quiet":                                {"cbb: connected to 593be491 at 10.0.0.2:8764\n", 0, 0},
		"a neighbour held up":                  {heldNeighbour, 0, 3},
		"one of them was lost":                 {heldNeighbour + silent, 1, 3},
		"lost, and nobody else has it":         {silent + nobody, 1, 0},
		"late to a copy from before the start": {strings.Replace(late, "0b000001", "0c000001", 1) + silent, 1, 0},
		"late, and the same line twice":        {silent + late + late, 0, 1},
		"never went":                           {nobody, 1, 0},
		"no way":                               {"cbb: no way to 593be491 for copy 0b000001\n", 1, 0},
		"refused":                              {"cbb: 593be491 did not take copy 0b000001: Code(3) too old\n", 1, 0},
		"replaced before its turn":             {"cbb: copy 0b000001 does not go to 593be491: a newer one took its place\n", 1, 0},
		"other things":                         {"cbb: no way to 593be491 for files\ncbb: 593be491 did not answer a question for its clock\n", 0, 0},
	} {
		if lost, late := copiesLost(c.log); lost != c.lost || late != c.late {
			t.Errorf("%s: %d lost and %d late, want %d and %d", name, lost, late, c.lost, c.late)
		}
	}
}

// The lines that the bench reads are those that the code writes.
func TestCopyLinesAreTheProducts(t *testing.T) {
	for file, want := range map[string][]string{
		"core/src/bus/member/send.rs": {
			`"{to:?} did not answer {}"`, `"no way to {to:?} for {}"`, `"{to:?} did not take {}: {code:?} {reason}"`,
			`"{} does not go to {to:?}: a newer one took its place"`, `format!("copy {id}")`,
		},
		"core/src/bus/node.rs": {`"{from:?} answered {what}, later than this device waits"`},
		"engine/src/cpb.rs":    {`"` + notTaken + `{id}, and no mailbox has it"`},
	} {
		b, err := os.ReadFile(filepath.Join("..", "..", file))
		if err != nil {
			t.Fatal(err)
		}
		for _, w := range want {
			if !strings.Contains(string(b), w) {
				t.Errorf("%s does not have %s", file, w)
			}
		}
	}
}

// fakeCbb is a cbb on this computer whose copies all devices have at once; what
// runs before each, with its number in n, may hold the neighbour up or lose one.
func fakeCbb(t *testing.T, before string) *Device {
	d := here(t)
	dir := t.TempDir()
	script := "#!/bin/sh\ncd " + dir + "\n" +
		"if [ \"$1\" = paste ]; then [ ! -e over ] || kill $(ps -o ppid= -p $PPID) && rm -f over; cat clip; exit; fi\n" +
		"n=$(($(cat n 2>/dev/null || echo 0) + 1)); echo $n >n\ncat >new\n" + before + "\nmv new clip\n"
	if err := os.WriteFile(filepath.Join(dir, "cbb"), []byte(script), 0o700); err != nil {
		t.Fatal(err)
	}
	t.Setenv("PATH", dir+string(os.PathListSeparator)+os.Getenv("PATH"))
	return d
}

// endWaiting ends the command that still waits for the copy: on a computer, not in
// a container, it outlives the ssh that began it.
func endWaiting(t *testing.T) {
	path, err := exec.LookPath("cbb")
	if err != nil {
		t.Fatal(err)
	}
	over := filepath.Join(filepath.Dir(path), "over")
	if err := os.WriteFile(over, nil, 0o600); err != nil {
		t.Fatal(err)
	}
	if err := eventually(t.Context(), 10*time.Second, func() error {
		if fileExists(over) {
			return errors.New("the command that waits goes on")
		}
		return nil
	}); err != nil {
		t.Error(err)
	}
}

// A neighbour that the computer holds up for five seconds, longer than a device
// waits for an answer, makes the copies later, and none is lost. A lot whose
// last copy never comes ends the case.
func TestCopiesTo(t *testing.T) {
	t.Run("held up", func(t *testing.T) {
		d := fakeCbb(t, `[ $n != 8 ] || { (sleep 5; mv held clip) >/dev/null 2>&1 & mv new held; exit 0; }`)
		start := time.Now()
		if err := copiesTo(t.Context(), d, d, 2*atATime, time.Minute); err != nil {
			t.Error(err)
		}
		if took := time.Since(start); took < 5*time.Second {
			t.Errorf("nothing was held up: %s", took)
		}
	})
	t.Run("lost", func(t *testing.T) {
		d := fakeCbb(t, `[ $n != 16 ] || exit 0`)
		defer endWaiting(t)
		err := copiesTo(t.Context(), d, d, 3*atATime, 4*time.Second)
		if err == nil || !strings.Contains(err.Error(), "copy 16 of 24 of here did not reach here") {
			t.Errorf("a lost copy: %v", err)
		}
	})
	t.Run("not made", func(t *testing.T) {
		d := fakeCbb(t, `[ $n != 3 ] || exit 1`)
		if err := copiesTo(t.Context(), d, d, atATime, time.Minute); err == nil {
			t.Error("a copy that cbb refused counts")
		}
	})
}
