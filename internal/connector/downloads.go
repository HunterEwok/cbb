// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package connector

import (
	"context"
	"errors"
	"fmt"
	"io/fs"
	"os"
	"path/filepath"
	"strings"

	"github.com/HunterEwok/cbb/internal/control"
	"github.com/HunterEwok/cbb/internal/mediafile"
)

// Files that another device sends to this one (docs/design.md, "Images and
// files") wait at the service, which says so with a files message. The
// connector saves each lot in the folder of received files in the user's
// downloads, and only then does the service forget it.

// partFolder is how the folder begins that a lot is in until it is whole.
const partFolder = ".cbb-part-"

// startSaver returns what to call when the service says that files wait: they
// are saved into dir on the side, until ctx is done. With no dir they stay.
func startSaver(ctx context.Context, socket, dir string, logf func(string, ...any)) func() {
	if dir == "" {
		return func() {}
	}
	wait := make(chan struct{}, 1)
	go func() {
		for {
			select {
			case <-ctx.Done():
				return
			case <-wait:
			}
			if err := saveWaiting(ctx, socket, dir, logf); err != nil && ctx.Err() == nil {
				logf("cbb: files of another device stay at the service: %v", err)
			}
		}
	}()
	return func() {
		select {
		case wait <- struct{}{}:
		default: // it looks for them already
		}
	}
}

// saveWaiting saves the files that wait at the service into dir, one lot
// after the other, until none is left or ctx is done.
func saveWaiting(ctx context.Context, socket, dir string, logf func(string, ...any)) error {
	for {
		next, err := ask(ctx, socket, control.Header{Op: control.OpFiles})
		if err != nil {
			return err
		}
		if next.Value == "" {
			return nil
		}
		saved, err := saveLot(ctx, socket, dir, next.Value)
		if err != nil {
			return err
		}
		if _, err := ask(ctx, socket, control.Header{Op: control.OpFilesTook, Value: next.Value}); err != nil {
			return err
		}
		logf("cbb: saved %d files and folders of %s in the downloads", len(saved), next.Name)
	}
}

// ask sends the service a request of its own connection.
func ask(ctx context.Context, socket string, h control.Header) (*control.Message, error) {
	c, err := control.Dial(socket)
	if err != nil {
		return nil, err
	}
	defer func() { _ = c.Close() }()
	stop := context.AfterFunc(ctx, func() { _ = c.Close() })
	defer stop()
	return c.Do(&control.Message{Header: h})
}

// saveLot saves the lot id into dir: whole in a folder of its own first,
// then each file and folder under a name that is free. It returns where
// they are.
func saveLot(ctx context.Context, socket, dir, id string) ([]string, error) {
	if err := os.MkdirAll(dir, 0o755); err != nil {
		return nil, err
	}
	part, err := os.MkdirTemp(dir, partFolder)
	if err != nil {
		return nil, err
	}
	defer func() { _ = os.RemoveAll(part) }()
	c, err := control.Dial(socket)
	if err != nil {
		return nil, err
	}
	defer func() { _ = c.Close() }()
	stop := context.AfterFunc(ctx, func() { _ = c.Close() })
	defer stop()
	if _, err := c.Do(&control.Message{Header: control.Header{Op: control.OpPasteMedia, Value: id}}); err != nil {
		return nil, err
	}
	top, err := mediafile.Save(c, part)
	if err != nil {
		return nil, err
	}
	if err := settle(part); err != nil {
		return nil, err
	}
	var saved []string
	for _, from := range top {
		to, err := freeName(dir, filepath.Base(from))
		if err == nil {
			err = os.Rename(from, to)
		}
		if err != nil {
			return nil, err
		}
		saved = append(saved, to)
	}
	return saved, nil
}

// settle writes the files under dir to the disk: the service forgets its own
// after this.
func settle(dir string) error {
	return filepath.WalkDir(dir, func(path string, e fs.DirEntry, err error) error {
		if err != nil || !e.Type().IsRegular() {
			return err
		}
		f, err := os.OpenFile(path, os.O_RDWR, 0)
		if err != nil {
			return err
		}
		return errors.Join(f.Sync(), f.Close())
	})
}

// freeName is where name goes in dir: under itself, or when that is taken
// with a number before its ending, as "photo (2).png".
func freeName(dir, name string) (string, error) {
	stem, ending := name, ""
	if dot := strings.LastIndex(name, "."); dot > 0 {
		stem, ending = name[:dot], name[dot:]
	}
	for n := 1; n < 10_000; n++ {
		at := filepath.Join(dir, name)
		if n > 1 {
			at = filepath.Join(dir, fmt.Sprintf("%s (%d)%s", stem, n, ending))
		}
		if _, err := os.Lstat(at); errors.Is(err, fs.ErrNotExist) {
			return at, nil
		} else if err != nil {
			return "", err
		}
	}
	return "", fmt.Errorf("%s has too many files named %s", dir, name)
}
