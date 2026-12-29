// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//go:build !windows

package agent

import (
	"path/filepath"
	"testing"
)

func TestXDGDownloads(t *testing.T) {
	const home = "/home/me"
	for conf, want := range map[string]string{
		"":                                  "",
		"# XDG_DOWNLOAD_DIR=\"$HOME/no\"\n": "",
		"XDG_DOWNLOAD_DIR=\"$HOME/Téléchargements\"\n":               "/home/me/Téléchargements",
		"XDG_DESKTOP_DIR=\"$HOME/D\"\nXDG_DOWNLOAD_DIR=\"/data/in\"": "/data/in",
		"XDG_DOWNLOAD_DIR=\"$HOME/\"\n":                              "",
		"XDG_DOWNLOAD_DIR=\"$HOME\"\n":                               "",
		"XDG_DOWNLOAD_DIR=\"in\"\n":                                  "",
	} {
		if got := xdgDownloads(conf, home); got != want {
			t.Errorf("%q names %q, want %q", conf, got, want)
		}
	}
}

func TestDownloads(t *testing.T) {
	home := t.TempDir()
	t.Setenv("HOME", home)
	t.Setenv("XDG_CONFIG_HOME", filepath.Join(home, "none"))
	if got, want := Downloads(), filepath.Join(home, "Downloads", "CBB"); got != want {
		t.Errorf("files go to %q, want %q", got, want)
	}
}
