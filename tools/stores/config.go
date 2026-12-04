// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"slices"
	"strings"

	"github.com/BurntSushi/toml"
)

// configFile says, for each store, whether this release reaches it, whether
// the tool may write there yet, and whether the release to everyone is the
// owner's step or the release's own (release.go). The release pull request edits it, so the tag's commit says what
// that release does in each store. No store has a default in the code: a
// store missing from it, or without a release mode, fails `stores check`.
const configFile = "apps/stores.toml"

// storeNames are the stores this tool reaches, as configFile and -skip name them.
var storeNames = []string{"play", "rustore", "appgallery", "harmony", "appstore", "aurora", "sailfish"}

// handStores have no publishing API: a release prepares their set to upload
// by hand (handsets.go), and configFile says only whether it does.
var handStores = []string{"aurora", "sailfish"}

// storeConfig is one store's table in configFile.
type storeConfig struct {
	// Enabled: this release reaches the store; Reason says why not.
	Enabled bool   `toml:"enabled"`
	Reason  string `toml:"reason"`
	// Write: the owner's first real run against the store passed, so a
	// published release writes there; until then it only plans (-dry-run),
	// and a write takes -first-write, run by a person.
	Write bool `toml:"write"`
	// Release: the release to everyone of the version the tag put on the
	// store's stage: "manual" (the owner's release step, `-release`), or
	// made by the release itself, "at-once" or "staged" (Percent of users
	// first).
	Release string  `toml:"release"`
	Percent float64 `toml:"percent"`
	// Track: Google Play's track the bundles go to.
	Track string `toml:"track"`
	// UpdatePriority: Google Play's in-app update priority (0 to 5) and
	// RuStore's update priority (0 to 5).
	UpdatePriority int `toml:"update-priority"`
}

// releaseModes are the release modes each store's API can do.
var releaseModes = map[string][]string{
	"play":       {"manual", "at-once", "staged"},
	"rustore":    {"manual", "at-once", "staged"},
	"appgallery": {"manual", "at-once", "staged"},
	"harmony":    {"manual", "at-once", "staged"},
	"appstore":   {"manual", "at-once", "staged"},
}

// rustorePercents are the shares RuStore takes for a staged release.
var rustorePercents = []float64{5, 10, 25, 50, 75}

// loadConfig reads configFile and checks every store's table.
func loadConfig(root string) (map[string]storeConfig, error) {
	data, err := os.ReadFile(filepath.Join(root, configFile))
	if err != nil {
		return nil, err
	}
	var cfg map[string]storeConfig
	md, err := toml.Decode(string(data), &cfg)
	if err != nil {
		return nil, fmt.Errorf("%s: %w", configFile, err)
	}
	var problems []string
	for _, k := range md.Undecoded() {
		problems = append(problems, fmt.Sprintf("%q is no setting", k.String()))
	}
	for name := range cfg {
		if !slices.Contains(storeNames, name) {
			problems = append(problems, fmt.Sprintf("[%s] is no store; the stores are %s", name, strings.Join(storeNames, ", ")))
		}
	}
	for _, name := range storeNames {
		c, ok := cfg[name]
		if !ok {
			problems = append(problems, fmt.Sprintf("[%s] is missing: every store says whether this release reaches it", name))
			continue
		}
		problems = append(problems, c.problems(name, md.IsDefined(name, "enabled"))...)
	}
	if len(problems) > 0 {
		return nil, fmt.Errorf("%s: %s", configFile, strings.Join(problems, "; "))
	}
	return cfg, nil
}

func (c storeConfig) problems(name string, enabledSet bool) []string {
	var p []string
	if !enabledSet {
		p = append(p, fmt.Sprintf("[%s] has no enabled", name))
	}
	if !c.Enabled && strings.TrimSpace(c.Reason) == "" {
		p = append(p, fmt.Sprintf("[%s] is off without a reason", name))
	}
	if slices.Contains(handStores, name) {
		if c.Write || c.Release != "" || c.Percent != 0 || c.Track != "" || c.UpdatePriority != 0 {
			p = append(p, fmt.Sprintf("[%s] has no publishing API: it takes enabled and reason only", name))
		}
		return p
	}
	if !slices.Contains(releaseModes[name], c.Release) {
		p = append(p, fmt.Sprintf("[%s] release is %q; it takes %s", name, c.Release, strings.Join(releaseModes[name], ", ")))
	}
	switch {
	case c.Release != "staged" && c.Percent != 0:
		p = append(p, fmt.Sprintf("[%s] has a percent but its release is not staged", name))
	case c.Release == "staged" && name == "rustore" && !slices.Contains(rustorePercents, c.Percent):
		p = append(p, fmt.Sprintf("[rustore] percent is %v; RuStore takes 5, 10, 25, 50 or 75", c.Percent))
	case c.Release == "staged" && name == "appstore" && c.Percent != 0:
		p = append(p, "[appstore] a staged release is Apple's 7-day phased release; it takes no percent")
	case c.Release == "staged" && name == "harmony" && c.Percent != 0:
		p = append(p, "[harmony] a staged release is AppGallery's 7-day phased release of a HarmonyOS app; it takes no percent")
	case c.Release == "staged" && name != "rustore" && name != "appstore" && name != "harmony" && (c.Percent <= 0 || c.Percent >= 100):
		p = append(p, fmt.Sprintf("[%s] percent is %v; a staged release needs more than 0 and less than 100", name, c.Percent))
	}
	if name == "play" {
		if !slices.Contains([]string{"internal", "alpha", "beta"}, c.Track) {
			p = append(p, fmt.Sprintf("[play] track is %q; a release goes to internal, alpha or beta, and production only by the release step (`stores play -release`)", c.Track))
		}
	} else if c.Track != "" {
		p = append(p, fmt.Sprintf("[%s] has a track; only Google Play has tracks", name))
	}
	if c.UpdatePriority < 0 || c.UpdatePriority > 5 {
		p = append(p, fmt.Sprintf("[%s] update-priority is %d; it is 0 to 5", name, c.UpdatePriority))
	}
	if c.UpdatePriority != 0 && name != "play" && name != "rustore" {
		p = append(p, fmt.Sprintf("[%s] has an update-priority; only Google Play and RuStore take one", name))
	}
	return p
}

// storeSetting reads one store's table, for a store command.
func storeSetting(root, store string) (storeConfig, error) {
	cfg, err := loadConfig(root)
	if err != nil {
		return storeConfig{}, err
	}
	return cfg[store], nil
}

// leftOut tells whether the store is off for this release, by configFile or
// by -skip (a comma-separated list); true when the command ends here.
// readOnly is a run that only reads a store: -check and -dry-run work on a
// store that is off, so the owner tries a key and a page before turning
// it on.
func readOnly(check, dryRun bool) bool {
	if check || dryRun {
		fmt.Println("a run that reads only, whatever apps/stores.toml says")
	}
	return check || dryRun
}

func leftOut(c storeConfig, store, flagList string) bool {
	why := ""
	for _, s := range strings.Split(flagList, ",") {
		if strings.TrimSpace(s) == store {
			why = "-skip " + flagList
		}
	}
	if why == "" && !c.Enabled {
		why = c.Reason
	}
	if why == "" {
		return false
	}
	msg := fmt.Sprintf("this release leaves out %s (%s)", store, why)
	if os.Getenv("GITHUB_ACTIONS") == "true" {
		msg = "::notice::" + msg
	}
	fmt.Println(msg)
	return true
}

// mayWrite tells whether a run writes to the store: never with -dry-run, and
// before the owner's first real run (write = false) only with -first-write.
func mayWrite(c storeConfig, store string, dryRun, firstWrite bool) (bool, error) {
	switch {
	case dryRun:
		return false, nil
	case c.Write || firstWrite:
		return true, nil
	}
	return false, errors.New(store + " has had no first real run yet (write = false in " + configFile +
		"): run it with -dry-run and compare, then once by hand with -first-write, then set write = true")
}
