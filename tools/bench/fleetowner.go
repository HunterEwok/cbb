// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"context"
	"errors"
	"os"
	"strconv"
	"strings"
	"syscall"
)

// Every container and network of the fleet carries the fleet's mark and the
// run that made it, so that runs beside each other on one controller, such as a
// week's soak and a case tried meanwhile, leave each other alone.
const (
	fleetMark  = "cbbbench=fleet"
	ownerLabel = "cbbbench.owner"
)

// owner names this run: its computer and its process there.
func owner() string {
	host, _ := os.Hostname()
	return host + "/" + strconv.Itoa(os.Getpid())
}

// runEnded reports whether the run that owner names has ended. A run on another
// computer, which shares this one's Docker, counts as going on.
func runEnded(name string) bool {
	host, pid, ok := strings.Cut(name, "/")
	n, err := strconv.Atoi(pid)
	if !ok || err != nil || name == owner() {
		return true
	}
	if here, _ := os.Hostname(); host != here {
		return false
	}
	p, err := os.FindProcess(n)
	return err != nil || errors.Is(p.Signal(syscall.Signal(0)), os.ErrProcessDone)
}

// cleanFleet removes what a run that has ended left behind, as when the
// controller lost its power during it.
func cleanFleet(ctx context.Context) {
	for _, kind := range []struct{ list, remove []string }{
		{[]string{"ps", "-a"}, []string{"rm", "-f", "-v"}},
		{[]string{"network", "ls"}, []string{"network", "rm"}},
	} {
		out, err := docker(ctx, append(kind.list, "--filter", "label="+fleetMark, "--format", `{{.ID}} {{.Label "`+ownerLabel+`"}}`)...)
		if err != nil {
			continue
		}
		if ids := leftBehind(out, runEnded); len(ids) > 0 {
			_, _ = docker(ctx, append(kind.remove, ids...)...)
		}
	}
}

// leftBehind picks from docker's list, an ID and its run on each line, those
// whose run has ended.
func leftBehind(list string, ended func(string) bool) []string {
	var ids []string
	for l := range strings.Lines(list) {
		id, run, _ := strings.Cut(strings.TrimSpace(l), " ")
		if id != "" && ended(run) {
			ids = append(ids, id)
		}
	}
	return ids
}
