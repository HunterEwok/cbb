// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Command clienthello takes the first TLS message that a browser on this
// computer sends to a web server, and compares it with the one that CBB sends
// like it (core/src/tls/hello, docs/cryptography.md, "A hello like a
// browser's"). It starts the browser without a window, with a profile of its
// own, for a page of a server in this program, and finds no other server, so
// nothing leaves the computer.
//
// Usage:
//
//	go run ./tools/clienthello capture [-browser google-chrome-stable] [-n 3] >core/src/tls/hello/chrome.json
//	go run ./tools/clienthello compare [-browser google-chrome-stable] [-n 3] [FILE]
//
// Each hello is answered with a HelloRetryRequest, as by a server that has none
// of the browser's key shares, and its second hello is read too. compare
// exits 1 when the browser's hello is not the one in FILE any more. A container
// without user namespaces needs -no-sandbox.
package main

import (
	"context"
	"encoding/json"
	"errors"
	"flag"
	"fmt"
	"io"
	"net"
	"os"
	"os/exec"
	"strings"
	"time"
)

const reference = "core/src/tls/hello/chrome.json"

// host is a name of no server; the browser is told where to find it.
const host = "example.test"

// taken is the file of a reference.
type taken struct {
	Browser string `json:"browser"`
	// Note says what was not taken from the browser.
	Note  string `json:"note,omitempty"`
	Hello *Hello `json:"hello"`
}

func main() {
	if err := run(os.Args[1:], os.Stdout); err != nil {
		fmt.Fprintln(os.Stderr, "clienthello:", err)
		os.Exit(1)
	}
}

func run(args []string, out io.Writer) error {
	if len(args) == 0 || args[0] != "capture" && args[0] != "compare" {
		return errors.New("usage: clienthello capture|compare [-browser PROGRAM] [-n 3] [-no-sandbox] [FILE]")
	}
	flags := flag.NewFlagSet(args[0], flag.ContinueOnError)
	browser := flags.String("browser", "google-chrome-stable", "the browser's program")
	n := flags.Int("n", 3, "how many connections to look at")
	noSandbox := flags.Bool("no-sandbox", false, "start the browser without its sandbox")
	if err := flags.Parse(args[1:]); err != nil {
		return err
	}
	ctx, cancel := context.WithTimeout(context.Background(), time.Duration(*n)*time.Minute)
	defer cancel()
	got, err := capture(ctx, *browser, *noSandbox, *n)
	if err != nil {
		return err
	}
	if args[0] == "capture" {
		b, err := json.MarshalIndent(got, "", "  ")
		if err != nil {
			return err
		}
		_, err = fmt.Fprintf(out, "%s\n", b)
		return err
	}
	file := reference
	if flags.NArg() > 0 {
		file = flags.Arg(0)
	}
	b, err := os.ReadFile(file)
	if err != nil {
		return err
	}
	var want taken
	if err := json.Unmarshal(b, &want); err != nil {
		return fmt.Errorf("%s: %w", file, err)
	}
	if want.Hello == nil {
		return fmt.Errorf("%s has no hello", file)
	}
	if d := differences(want.Hello, got.Hello); len(d) > 0 {
		return fmt.Errorf("%s has another hello than %s in %s:\n  %s", got.Browser, want.Browser, file, strings.Join(d, "\n  "))
	}
	_, err = fmt.Fprintf(out, "%s has the hello of %s in %s: %s\n", got.Browser, want.Browser, file, got.Hello.JA4)
	return err
}

// capture takes n connections and fails when their hellos say different things.
func capture(ctx context.Context, browser string, noSandbox bool, n int) (*taken, error) {
	version, err := exec.CommandContext(ctx, browser, "--version").Output()
	if err != nil {
		return nil, fmt.Errorf("%s --version: %w", browser, err)
	}
	got := &taken{Browser: strings.TrimSpace(string(version))}
	for i := range max(n, 1) {
		first, second, err := connection(ctx, browser, noSandbox)
		if err != nil {
			return nil, err
		}
		if d := retryDifferences(first, second, retryGroup); len(d) > 0 {
			return nil, fmt.Errorf("asked for another key share, the browser sent:\n  %s", strings.Join(d, "\n  "))
		}
		if got.Hello == nil {
			got.Hello = &first.Hello
		} else if d := differences(got.Hello, &first.Hello); len(d) > 0 {
			return nil, fmt.Errorf("connection %d has another hello than the first one:\n  %s", i+1, strings.Join(d, "\n  "))
		}
	}
	return got, nil
}

// connection starts the browser and gives the two hellos of its connection.
func connection(ctx context.Context, browser string, noSandbox bool) (*seen, *seen, error) {
	profile, err := os.MkdirTemp("", "clienthello")
	if err != nil {
		return nil, nil, err
	}
	defer func() { _ = os.RemoveAll(profile) }()
	l, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		return nil, nil, err
	}
	defer func() { _ = l.Close() }()
	args := []string{
		"--headless=new", "--disable-gpu", "--no-first-run", "--no-proxy-server",
		"--user-data-dir=" + profile,
		"--host-resolver-rules=MAP " + host + " " + l.Addr().String() + ", MAP * ~NOTFOUND",
		"https://" + host + "/",
	}
	if noSandbox {
		args = append([]string{"--no-sandbox"}, args...)
	}
	ctx, cancel := context.WithTimeout(ctx, 30*time.Second)
	cmd := exec.CommandContext(ctx, browser, args...)
	var said strings.Builder
	cmd.Stderr = &said
	if err := cmd.Start(); err != nil {
		cancel()
		return nil, nil, err
	}
	stopped := context.AfterFunc(ctx, func() { _ = l.Close() })
	defer func() {
		stopped()
		cancel()
		_ = cmd.Wait()
	}()
	for {
		c, err := l.Accept()
		if err != nil {
			return nil, nil, fmt.Errorf("the browser did not connect: %w\n%s", err, said.String())
		}
		first, second, err := hellos(c)
		_ = c.Close()
		// The browser may open connections that it leaves empty.
		if errors.Is(err, io.EOF) {
			continue
		}
		return first, second, err
	}
}
