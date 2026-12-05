// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"errors"
	"fmt"
	"slices"
)

// Every store's release to everyone is the same step: `stores STORE
// -release -version-code N -percent P`, run by the owner from the release's
// tag (the stores workflow), or by the release itself when apps/stores.toml
// says release = "at-once" or "staged" for that store. It moves on the
// version the tag already put on the store's own stage, never a new upload:
//
//   - Google Play: the testing track's release to production;
//   - the App Store: the approved version that waits for its developer
//     ("Manually release this version"), released;
//   - RuStore: the approved version (publication type manual), published;
//   - AppGallery: the version the tag filled in, submitted for review, and
//     released when it passes (the Publishing API has no hold after
//     approval).
//
// The guards are the same for every store: the version is named (its
// version code, which the store must hold), the share is typed, a store
// whose first real run has not passed (write = false) refuses, and a dry run
// (-dry-run) reads the store and writes nothing.

// releaseRequest is one run of the release step.
type releaseRequest struct {
	code    int64
	percent float64
	dryRun  bool
}

// versionName is the version a version code stands for (versionCode =
// X*10000 + Y*100 + Z, as tools/repocheck checks).
func versionName(code int64) string {
	return fmt.Sprintf("%d.%d.%d", code/10000, code/100%100, code%100)
}

// releaseCheck refuses a release step a store cannot take: no version
// code, no share or one the store does not take, or a store whose first real
// run has not passed.
func releaseCheck(store string, cfg storeConfig, r releaseRequest) error {
	if r.code <= 0 || r.percent <= 0 || r.percent > 100 {
		return usageError("-release needs -version-code N and -percent 1 to 100 (100: everyone), both typed")
	}
	switch store {
	case "rustore":
		if !slices.Contains(append(rustorePercents, 100), r.percent) {
			return usageError("RuStore releases to 5, 10, 25, 50, 75 or 100 percent of users")
		}
	case "harmony":
		if r.percent != 100 {
			return usageError("AppGallery releases a HarmonyOS app to everyone (-percent 100), or by its 7-day phased release (-percent 100 -phased); it takes no other share")
		}
	case "appstore":
		if r.percent != 100 {
			return usageError("the App Store releases to everyone (-percent 100), or by Apple's 7-day phased release (-percent 100 -phased); it takes no other share")
		}
	}
	if !r.dryRun && !cfg.Write {
		return errors.New(store + " has had no first real run yet (write = false in " + configFile + "): release to everyone waits until it has")
	}
	return nil
}

// autoRelease is the release step a release makes by itself, when
// apps/stores.toml's release is "at-once" or "staged"; false for "manual",
// which leaves it to the owner.
func autoRelease(cfg storeConfig, code int64) (releaseRequest, bool) {
	switch cfg.Release {
	case "at-once":
		return releaseRequest{code: code, percent: 100}, true
	case "staged":
		return releaseRequest{code: code, percent: cfg.Percent}, true
	}
	return releaseRequest{}, false
}
