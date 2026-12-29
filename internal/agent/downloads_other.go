// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//go:build !windows

package agent

import (
	"io/fs"
	"os"
	"path/filepath"
	"runtime"
	"strings"
)

// downloads is Downloads in the home folder, or on a desktop with XDG user
// folders the one that user-dirs.dirs names.
func downloads() string {
	home, err := os.UserHomeDir()
	if err != nil {
		return ""
	}
	if runtime.GOOS != "darwin" {
		if conf, err := os.UserConfigDir(); err == nil {
			if b, err := fs.ReadFile(os.DirFS(conf), "user-dirs.dirs"); err == nil {
				if dir := xdgDownloads(string(b), home); dir != "" {
					return dir
				}
			}
		}
	}
	return filepath.Join(home, "Downloads")
}

// xdgDownloads is the downloads folder that a user-dirs.dirs names: an
// absolute path, or one from $HOME; "" when it names none, or the home
// folder itself, which stands for none.
func xdgDownloads(conf, home string) string {
	for line := range strings.Lines(conf) {
		v, ok := strings.CutPrefix(strings.TrimSpace(line), "XDG_DOWNLOAD_DIR=")
		if !ok {
			continue
		}
		v = strings.Trim(v, `"`)
		if rest, ok := strings.CutPrefix(v, "$HOME"); ok {
			v = home + rest
		}
		if v = filepath.Clean(v); filepath.IsAbs(v) && v != filepath.Clean(home) {
			return v
		}
	}
	return ""
}
