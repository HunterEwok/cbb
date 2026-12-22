// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Command forge is the bench's stand-in for an attacker and for the
// outside world (docs/maintainers/testbench-catalogue.md): in a fleet
// container it plays what a member must withstand or talk to, one case per
// run. The control socket's cases are in control.go, the TVs in tv.go, the
// mDNS records in mdns.go, watching the writes in watch.go, random bytes
// and the control socket fuzzed in fuzz.go, looking for a text in the
// services' memory in memscan.go. It is never part of a release.
package main

import (
	"flag"
	"fmt"
	"os"
	"strings"
)

func main() {
	addr := flag.String("addr", "", "the target's member port, HOST:PORT")
	socket := flag.String("socket", "", "the control socket's cases: its path, if not the default")
	flag.Parse()
	if flag.Arg(0) == "memscan" {
		// forge memscan TEXT looks for TEXT in the services' memory.
		if err := runMemscan(flag.Arg(1)); err != nil {
			fmt.Fprintln(os.Stderr, "forge:", err)
			os.Exit(1)
		}
		return
	}
	if kind, ok := strings.CutPrefix(flag.Arg(0), "tv:"); ok {
		// forge -addr DIR tv:KIND plays a TV, writing what it saw in DIR.
		if err := runTV(kind, *addr); err != nil {
			fmt.Fprintln(os.Stderr, "forge:", err)
			os.Exit(1)
		}
		return
	}
	if flag.NArg() > 0 && fuzzCase(flag.Arg(0)) {
		if err := runFuzz(*addr, *socket, flag.Arg(0)); err != nil {
			fmt.Fprintln(os.Stderr, "forge:", err)
			os.Exit(1)
		}
		return
	}
	if flag.NArg() > 0 && probeCase(flag.Arg(0)) {
		if err := runProbe(flag.Arg(0)); err != nil {
			fmt.Fprintln(os.Stderr, "forge:", err)
			os.Exit(1)
		}
		return
	}
	if flag.NArg() > 0 && mdnsCase(flag.Arg(0)) {
		if err := runMDNS(*addr, flag.Arg(0)); err != nil {
			fmt.Fprintln(os.Stderr, "forge:", err)
			os.Exit(1)
		}
		return
	}
	if flag.NArg() > 0 && watchCase(flag.Arg(0)) {
		if err := runWatch(*socket, flag.Arg(0)); err != nil {
			fmt.Fprintln(os.Stderr, "forge:", err)
			os.Exit(1)
		}
		return
	}
	if flag.NArg() > 0 && controlCase(flag.Arg(0)) {
		if err := runControl(*socket, flag.Args()); err != nil {
			fmt.Fprintln(os.Stderr, "forge:", err)
			os.Exit(1)
		}
		return
	}
	fmt.Fprintf(os.Stderr, "forge: no case %q\n", strings.Join(flag.Args(), " "))
	os.Exit(2)
}
