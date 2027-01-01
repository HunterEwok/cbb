// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//go:build !windows

package agent

import (
	"testing"

	"github.com/HunterEwok/cbb/internal/vectortest"
)

// TestDownloadsVectors checks testdata/agent/downloads.json: the downloads
// folder that a user-dirs.dirs names, "" for none.
func TestDownloadsVectors(t *testing.T) {
	type vector struct {
		Conf vectortest.Raw `json:"conf"`
		Home string         `json:"home"`
		Want vectortest.Raw `json:"want"`
	}
	var v []vector
	add := func(home string, confs ...string) {
		for _, conf := range confs {
			v = append(v, vector{vectortest.Raw(conf), home, vectortest.Raw(xdgDownloads(conf, home))})
		}
	}
	add("/home/me",
		"",
		"# XDG_DOWNLOAD_DIR=\"$HOME/no\"\n",
		"XDG_DOWNLOAD_DIR=\"$HOME/Téléchargements\"\n",
		"XDG_DESKTOP_DIR=\"$HOME/D\"\nXDG_DOWNLOAD_DIR=\"/data/in\"",
		"XDG_DOWNLOAD_DIR=\"$HOME/\"\n",
		"XDG_DOWNLOAD_DIR=\"$HOME\"\n",
		"XDG_DOWNLOAD_DIR=\"in\"\n",
		"  XDG_DOWNLOAD_DIR=\"$HOME/a\"  \r\n",
		"XDG_DOWNLOAD_DIR=$HOME/bare\n",
		"XDG_DOWNLOAD_DIR=\"/data//x/../in/\"\n",
		"XDG_DOWNLOAD_DIR=\"/home/me/\"\n",
		"XDG_DOWNLOAD_DIR=\"/home/you/../me\"\n",
		"XDG_DOWNLOAD_DIR=\"\"\n",
		"XDG_DOWNLOAD_DIR=\"/\"\n",
		"XDG_DOWNLOAD_DIR=\"/../..\"\n",
		"XDG_DOWNLOAD_DIR=\"rel\"\nXDG_DOWNLOAD_DIR=\"/second\"\n",
		"XDG_DOWNLOAD_DIR=\"/first\"\nXDG_DOWNLOAD_DIR=\"/second\"\n",
		"XDG_DOWNLOAD_DIR =\"/space\"\n",
		"export XDG_DOWNLOAD_DIR=\"/exported\"\n",
		"XDG_DOWNLOAD_DIR=\"/a/$HOME/b\"\n",
		"XDG_DOWNLOAD_DIR=\"/with space/é\" \n",
		"XDG_DOWNLOAD_DIR=\"/not\xffutf8\"\n",
		"XDG_DOWNLOAD_DIR=\"\"/quotes\"\"\n",
	)
	add("/home/me/", "XDG_DOWNLOAD_DIR=\"$HOME/x\"\n", "XDG_DOWNLOAD_DIR=\"$HOME\"\n", "XDG_DOWNLOAD_DIR=\"/home/me\"\n")
	add("/", "XDG_DOWNLOAD_DIR=\"$HOME/x\"\n", "XDG_DOWNLOAD_DIR=\"/\"\n")
	vectortest.Check(t, "downloads.json", map[string]any{"xdg_downloads": v})
}
