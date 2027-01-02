// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"context"
	"errors"
	"fmt"
	"io"
	"regexp"
	"strings"
	"sync"
	"time"
)

// talk is a command that asks as it goes, such as cbb pair: the bench reads
// what it shows and answers, as the person at the device does.
type talk struct {
	d      *Device
	cmd    string
	in     io.WriteCloser
	cancel context.CancelFunc

	mu   sync.Mutex
	out  []byte
	read int           // how much of out the last see went past
	news chan struct{} // out has grown

	done chan struct{} // closed when the command ended, with err
	err  error
}

// startTalk starts the command on d; stop ends it if it still runs.
func startTalk(ctx context.Context, d *Device, cmd string) (*talk, error) {
	ctx, cancel := context.WithCancel(ctx)
	t := &talk{d: d, cmd: cmd, cancel: cancel, news: make(chan struct{}, 1), done: make(chan struct{})}
	c := command(ctx, d, cmd)
	c.Stdout, c.Stderr, c.WaitDelay = t, t, 5*time.Second
	in, err := c.StdinPipe()
	if err == nil {
		t.in = in
		err = c.Start()
	}
	if err != nil {
		cancel()
		return nil, &RunError{Device: d.Name, Cmd: cmd, Err: err}
	}
	go func() {
		t.err = c.Wait()
		close(t.done)
	}()
	return t, nil
}

func (t *talk) Write(p []byte) (int, error) {
	t.mu.Lock()
	t.out = append(t.out, p...)
	t.mu.Unlock()
	select {
	case t.news <- struct{}{}:
	default:
	}
	return len(p), nil
}

// shown is all the command showed, without the lines of a QR code.
func (t *talk) shown() string {
	t.mu.Lock()
	defer t.mu.Unlock()
	var b strings.Builder
	for l := range strings.Lines(string(t.out)) {
		if !strings.ContainsAny(l, "▀▄█") {
			b.WriteString(l)
		}
	}
	return b.String()
}

// next finds re in what the command showed since the last find.
func (t *talk) next(re *regexp.Regexp) []string {
	t.mu.Lock()
	defer t.mu.Unlock()
	at := re.FindSubmatchIndex(t.out[t.read:])
	if at == nil {
		return nil
	}
	m := make([]string, len(at)/2)
	for i := range m {
		if at[2*i] >= 0 {
			m[i] = string(t.out[t.read+at[2*i] : t.read+at[2*i+1]])
		}
	}
	t.read += at[1]
	return m
}

func (t *talk) failed(err error) error {
	return &RunError{Device: t.d.Name, Cmd: t.cmd, Err: err, Output: t.shown()}
}

// ended reports whether the command has ended.
func (t *talk) ended() bool {
	select {
	case <-t.done:
		return true
	default:
		return false
	}
}

// see waits until the command shows re after what the last see found, and
// returns the match. with, when it is there, is the command at the other
// device: once that one failed, nothing more comes here.
func (t *talk) see(re *regexp.Regexp, timeout time.Duration, with ...*talk) ([]string, error) {
	late := time.NewTimer(timeout)
	defer late.Stop()
	var other <-chan struct{}
	if len(with) > 0 {
		other = with[0].done
	}
	for {
		// Whether it ended comes first: its last words are in out then.
		over := t.ended()
		if m := t.next(re); m != nil {
			return m, nil
		}
		if over {
			why := t.err
			if why == nil {
				why = errors.New("it ended")
			}
			return nil, t.failed(fmt.Errorf("%w before it showed %q", why, re))
		}
		select {
		case <-t.news:
		case <-t.done:
		case <-other:
			if with[0].err != nil {
				return nil, with[0].failed(with[0].err)
			}
			other = nil
		case <-late.C:
			return nil, t.failed(fmt.Errorf("it did not show %q within %s", re, timeout))
		}
	}
}

// say types a line.
func (t *talk) say(line string) error {
	if _, err := io.WriteString(t.in, line+"\n"); err != nil {
		return t.failed(fmt.Errorf("it takes no answer: %w", err))
	}
	return nil
}

// wait waits until the command ends by itself.
func (t *talk) wait(timeout time.Duration) error {
	select {
	case <-t.done:
		return nil
	case <-time.After(timeout):
		return t.failed(fmt.Errorf("it did not end within %s", timeout))
	}
}

// end waits until the command ends by itself, and returns how it failed.
func (t *talk) end(timeout time.Duration) error {
	if err := t.wait(timeout); err != nil {
		return err
	}
	if t.err != nil {
		return t.failed(t.err)
	}
	return nil
}

// refuses waits until the command fails, having shown want.
func (t *talk) refuses(want string, timeout time.Duration) error {
	if err := t.wait(timeout); err != nil {
		return err
	}
	if t.err == nil {
		return t.failed(errors.New("it did not fail"))
	}
	if !strings.Contains(strings.ToLower(t.shown()), strings.ToLower(want)) {
		return t.failed(fmt.Errorf("it does not say %q", want))
	}
	return nil
}

// close says that nothing more is typed, on which a command that reads lines
// ends by itself, and stops one that does not.
func (t *talk) close() {
	_ = t.in.Close()
	_ = t.wait(time.Second)
	t.stop()
}

// stop ends the command, if it still runs.
func (t *talk) stop() {
	if t.ended() {
		t.cancel()
		return
	}
	t.cancel()
	<-t.done
	if t.d.OS == "fleet" {
		// docker exec leaves the command running when its client goes. The
		// pattern does not name itself.
		pattern := "[" + t.cmd[:1] + "]" + regexp.QuoteMeta(t.cmd[1:])
		_, _ = Run(context.Background(), t.d, "pkill -f "+shellQuote(pattern)+" || true", "")
	}
}
