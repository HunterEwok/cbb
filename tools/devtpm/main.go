// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Command devtpm gives cbb a TPM for its tests and for development, with
// no TPM in the machine: swtpm, a software TPM, with an EK certificate of
// a test maker in it (tpmtest.Provision), and cbb-helper built with the
// test hooks (internal/testhook), the only build that reads
// CBB_TPM_SIMULATOR and CBB_TEST_TPM_ROOTS. A release helper reads
// neither, so it never takes this TPM or this maker.
//
//	devtpm run [-helper PATH] [--] COMMAND [ARG...]
//	devtpm swtpm
//
// run starts the TPM, builds the helper (or takes PATH, built with the
// test hooks), and runs the command with CBB_HELPER naming the helper,
// CBB_TPM_SIMULATOR the TPM and CBB_TEST_TPM_ROOTS the maker's
// certificates: a cbb built with the feature testhooks then keeps its keys
// in this TPM and proves them to its group's root. It exits as the command
// did, with the TPM stopped and its state removed.
//
// swtpm starts one such TPM, prints a line of JSON, {"simulator": ADDR,
// "roots": FILE}, and stops it when its standard input ends: cbb's Rust
// tests start one for each test with it (member/src/helper.rs).
package main

import (
	"bufio"
	"encoding/json"
	"encoding/pem"
	"errors"
	"flag"
	"fmt"
	"io"
	"os"
	"os/exec"
	"os/signal"
	"path/filepath"
	"runtime"

	"github.com/HunterEwok/cbb/internal/tpmkey/tpmtest"
)

func main() {
	if len(os.Args) < 2 {
		usage()
	}
	var err error
	code := 0
	switch os.Args[1] {
	case "run":
		code, err = run(os.Args[2:])
	case "swtpm":
		err = serve(os.Stdin, os.Stdout)
	default:
		usage()
	}
	if err != nil {
		fmt.Fprintln(os.Stderr, "devtpm:", err)
		os.Exit(1)
	}
	os.Exit(code)
}

func usage() {
	fmt.Fprintln(os.Stderr, "usage: devtpm run [-helper PATH] [--] COMMAND [ARG...]\n       devtpm swtpm")
	os.Exit(2)
}

// A tpm is a swtpm with the test maker's EK certificate, its state and the
// maker's certificates in dir.
type tpm struct {
	dir   string
	sim   *tpmtest.Sim
	roots string
}

// start starts a TPM in a new temporary directory.
func start() (*tpm, error) {
	dir, err := os.MkdirTemp("", "cbb-devtpm-")
	if err != nil {
		return nil, err
	}
	state := filepath.Join(dir, "state")
	if err := os.Mkdir(state, 0o700); err != nil {
		_ = os.RemoveAll(dir)
		return nil, err
	}
	sim, err := tpmtest.Launch(state)
	if err != nil {
		_ = os.RemoveAll(dir)
		return nil, err
	}
	t := &tpm{dir: dir, sim: sim, roots: filepath.Join(dir, "roots.pem")}
	certs, err := tpmtest.Provision(sim.Addr)
	if err == nil {
		var b []byte
		for _, c := range certs {
			b = append(b, pem.EncodeToMemory(&pem.Block{Type: "CERTIFICATE", Bytes: c.Raw})...)
		}
		err = os.WriteFile(t.roots, b, 0o600)
	}
	if err != nil {
		t.stop()
		return nil, fmt.Errorf("the TPM's EK certificate: %w", err)
	}
	return t, nil
}

func (t *tpm) stop() {
	t.sim.Stop()
	_ = os.RemoveAll(t.dir)
}

// serve starts a TPM, writes where it is to out and stops it when in ends.
func serve(in io.Reader, out io.Writer) error {
	t, err := start()
	if err != nil {
		return err
	}
	defer t.stop()
	line, err := json.Marshal(map[string]string{"simulator": t.sim.Addr, "roots": t.roots})
	if err != nil {
		return err
	}
	if _, err := fmt.Fprintf(out, "%s\n", line); err != nil {
		return err
	}
	_, _ = io.Copy(io.Discard, bufio.NewReader(in))
	return nil
}

// run runs the command of args with a TPM and a helper, and returns its
// exit code.
func run(args []string) (int, error) {
	fs := flag.NewFlagSet("run", flag.ContinueOnError)
	helper := fs.String("helper", "", "cbb-helper built with the test hooks (built here when empty)")
	if err := fs.Parse(args); err != nil {
		return 2, nil
	}
	if fs.NArg() == 0 {
		usage()
	}
	t, err := start()
	if err != nil {
		return 0, err
	}
	defer t.stop()
	if *helper == "" {
		*helper = filepath.Join(t.dir, "bin", "cbb-helper")
		if runtime.GOOS == "windows" {
			*helper += ".exe"
		}
		build := exec.Command("go", "build", "-tags", "testhooks", "-o", *helper, "github.com/HunterEwok/cbb/cmd/cbb-helper")
		build.Stdout, build.Stderr = os.Stderr, os.Stderr
		if err := build.Run(); err != nil {
			return 0, fmt.Errorf("building cbb-helper: %w", err)
		}
	}
	cmd := exec.Command(fs.Arg(0), fs.Args()[1:]...)
	cmd.Stdin, cmd.Stdout, cmd.Stderr = os.Stdin, os.Stdout, os.Stderr
	cmd.Env = append(os.Environ(),
		"CBB_HELPER="+*helper,
		"CBB_TPM_SIMULATOR="+t.sim.Addr,
		"CBB_TEST_TPM_ROOTS="+t.roots)
	// An interrupt reaches the command, which ends; the TPM stops after it.
	signal.Ignore(os.Interrupt)
	err = cmd.Run()
	var exit *exec.ExitError
	if errors.As(err, &exit) {
		return exit.ExitCode(), nil
	}
	if err != nil {
		return 0, err
	}
	return 0, nil
}
