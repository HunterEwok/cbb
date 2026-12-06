// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Command simcov reads what the group simulator's guided search and its
// coverage runs leave (docs/testing.md, "The simulation"):
//
//	go run ./tools/simcov enough [-min 30m] [-require] LOG
//	go run ./tools/simcov rules -coverage OUT/coverage.json [-cases DIR] [-o PAGE]
//
// enough reads the log of tools/sim/fuzz.sh run (each line the second it
// came, then libFuzzer's line) and says whether the search was enough:
// it ran at least -min, and neither the code it covers ("cov") nor the
// code and group states together ("ft", which counts the simulator's
// facts too) grew in the last third of it. With -require it exits 1 when
// the search was not enough, as before a release.
//
// rules writes the table of docs/protocol.md, section 10, against the
// simulation (rules.go).
package main

import (
	"bufio"
	"errors"
	"flag"
	"fmt"
	"io"
	"os"
	"regexp"
	"strconv"
	"strings"
	"time"
)

func main() {
	if len(os.Args) < 2 {
		fmt.Fprintln(os.Stderr, "usage: simcov enough [-min 30m] [-require] LOG | rules -coverage FILE [-cases DIR] [-o PAGE]")
		os.Exit(2)
	}
	var err error
	switch os.Args[1] {
	case "enough":
		err = enoughCmd(os.Args[2:], os.Stdout)
	case "rules":
		err = rulesCmd(os.Args[2:], os.Stdout)
	default:
		err = fmt.Errorf("unknown command %q", os.Args[1])
	}
	if err != nil {
		fmt.Fprintln(os.Stderr, "simcov:", err)
		os.Exit(1)
	}
}

var errNotEnough = errors.New("the search was not enough")

func enoughCmd(args []string, w io.Writer) error {
	fs := flag.NewFlagSet("enough", flag.ContinueOnError)
	minimum := fs.Duration("min", 30*time.Minute, "the shortest search that can be enough")
	require := fs.Bool("require", false, "exit 1 when the search was not enough")
	if err := fs.Parse(args); err != nil {
		return err
	}
	if fs.NArg() != 1 {
		return errors.New("enough takes one log")
	}
	f, err := os.Open(fs.Arg(0))
	if err != nil {
		return err
	}
	defer func() { _ = f.Close() }()
	s, err := readSearch(f)
	if err != nil {
		return err
	}
	v := s.verdict(*minimum)
	if _, err := fmt.Fprintln(w, v.text); err != nil {
		return err
	}
	if *require && !v.enough {
		return errNotEnough
	}
	return nil
}

// search is what a log of the guided search says.
type search struct {
	elapsed  int // seconds from the start to the last line
	cov, ft  int // the most code, and code with states, covered
	grew     int // the second cov or ft last grew
	inputs   int // the inputs the search kept (libFuzzer's corp)
	failures int // lines that report a failure
}

var (
	covRe   = regexp.MustCompile(`\bcov: (\d+) ft: (\d+)`)
	corpRe  = regexp.MustCompile(`\bcorp: (\d+)`)
	crashRe = regexp.MustCompile(`(==\d+== ERROR: libFuzzer|panicked at|sim schedule failed)`)
)

// readSearch reads a log: "SECONDS LINE" each, after an optional
// "start EPOCH" line.
func readSearch(r io.Reader) (search, error) {
	var s search
	sc := bufio.NewScanner(r)
	sc.Buffer(make([]byte, 1<<20), 1<<20)
	for sc.Scan() {
		line := sc.Text()
		head, rest, ok := strings.Cut(line, " ")
		if !ok || head == "start" {
			continue
		}
		t, err := strconv.Atoi(head)
		if err != nil {
			continue
		}
		if t > s.elapsed {
			s.elapsed = t
		}
		if crashRe.MatchString(rest) {
			s.failures++
		}
		m := covRe.FindStringSubmatch(rest)
		if m == nil {
			continue
		}
		cov, _ := strconv.Atoi(m[1])
		ft, _ := strconv.Atoi(m[2])
		if cov > s.cov || ft > s.ft {
			s.grew = t
		}
		s.cov, s.ft = max(s.cov, cov), max(s.ft, ft)
		if c := corpRe.FindStringSubmatch(rest); c != nil {
			s.inputs, _ = strconv.Atoi(c[1])
		}
	}
	if err := sc.Err(); err != nil {
		return s, err
	}
	if s.cov == 0 {
		return s, errors.New("the log has no coverage line: did the search run?")
	}
	return s, nil
}

type verdict struct {
	enough bool
	text   string
}

// verdict applies the stop criterion: at least minimum long, and no
// growth in the last third.
func (s search) verdict(minimum time.Duration) verdict {
	elapsed := time.Duration(s.elapsed) * time.Second
	quiet := time.Duration(s.elapsed-s.grew) * time.Second
	head := fmt.Sprintf("search: %s, %d inputs kept, coverage %d (code), %d (code and group states), last growth at %s",
		elapsed, s.inputs, s.cov, s.ft, time.Duration(s.grew)*time.Second)
	switch {
	case elapsed < minimum:
		return verdict{false, head + fmt.Sprintf("; not enough: shorter than %s", minimum)}
	case 3*quiet < elapsed:
		return verdict{false, head + fmt.Sprintf("; not enough: it still grew in the last third (quiet for %s of %s)", quiet, elapsed)}
	}
	return verdict{true, head + fmt.Sprintf("; enough: no growth for the last %s of %s", quiet, elapsed)}
}
