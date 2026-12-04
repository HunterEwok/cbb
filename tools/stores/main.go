// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Command stores sends a release to the app stores that have a publishing API,
// with the store pages kept in the repository (docs/maintainers/maintaining.md,
// "Publishing to the stores"):
//
//	stores check                          the store pages, without a network
//	stores setting STORE                  apps/stores.toml's word on STORE, for a workflow
//	stores play [-key KEY.json] PHONE.aab [WEAR.aab]
//	stores rustore [-check] [BUNDLE]
//	stores appgallery [-check] [-package ID] [PACKAGE]
//	stores appstore [-check] -version X.Y.Z -build N [-submit]
//	stores STORE -release -version-code N -percent P   release to everyone
//	stores aurora|sailfish -out DIR RPM...       the set to upload by hand (handsets.go)
//
// apps/stores.toml at the release's tag says, for each store (play, rustore,
// appgallery, harmony, appstore, and the hand-upload stores aurora and
// sailfish), whether the release reaches it, whether the
// tool writes there, and whether release to everyone is the owner's step
// (release.go) or the release's own; -skip
// leaves a store out of one run. The file has no defaults: a store or a
// setting it lacks is an error. Every store command takes -dry-run, which
// reads the store and prints what a run would change, writing nothing; a
// store with write = false takes only a dry run, or the owner's -first-write.
//
// Each store gets the bundle or build, the texts in every language the pages
// have, the pictures, the version's "What's new", and is asked to review the
// version where its API can. What only a person can do (first versions, forms,
// testing stages the APIs do not reach, the upload to RuStore's Aurora OS card and
// to Jolla Harbour, which have no API) stays in the stores' consoles; for the
// last two the release makes a checked set to upload, with the steps. The keys come from the environment or a file, never
// from a flag's value, so they stay out of the process list.
package main

import (
	"errors"
	"flag"
	"fmt"
	"os"
	"slices"
	"strings"
)

const usage = `usage:
  stores check [-root DIR]
  stores setting [-root DIR] STORE   (prints and sets in $GITHUB_OUTPUT: enabled=true|false, write=true|false)
  every store command reads apps/stores.toml and takes -dry-run, -first-write and -skip STORE,...
  stores play [-key KEY.json] [-check] [-package ID] [-listing=false] [-root DIR] PHONE.aab [WEAR.aab]
  stores rustore [-check] [-package ID] [-root DIR] [BUNDLE]
  stores appgallery [-check] [-key FILE] [-package tools.cbb|tools.cbb.ark] [-root DIR] [PACKAGE]
  stores appstore [-check] [-bundle-id ID] -version X.Y.Z -build N [-submit] [-root DIR]
  stores play|rustore|appgallery|appstore -release -version-code N -percent P [-dry-run]   (release to everyone;
        appgallery -package tools.cbb.ark for HarmonyOS, -percent 100 [-phased]; appstore -percent 100 [-phased])
  stores aurora [-root DIR] -out DIR cbb-rustore-aurora-X.Y.Z-32bit.rpm cbb-rustore-aurora-X.Y.Z-64bit.rpm
  stores sailfish [-root DIR] -out DIR cbb-sailfish-X.Y.Z-armv7hl.rpm cbb-sailfish-X.Y.Z-aarch64.rpm
        (the set to upload by hand, with the store's steps)
  keys: play $PLAY_ACCESS_TOKEN or -key; rustore $RUSTORE_KEY_ID, $RUSTORE_KEY;
        appgallery $APPGALLERY_SERVICE_ACCOUNT or -key; appstore $ASC_KEY, $ASC_KEY_ID, $ASC_ISSUER_ID`

func main() { os.Exit(run(os.Args[1:])) }

// run runs one command and returns the process's exit code: 2 for a wrong
// command line, 1 for a failure.
func run(args []string) int {
	if len(args) < 1 {
		fmt.Fprintln(os.Stderr, usage)
		return 2
	}
	commands := map[string]func([]string) error{
		"check": checkCommand, "setting": settingCommand, "play": playCommand,
		"rustore": rustoreCommand, "appgallery": appgalleryCommand, "appstore": appstoreCommand,
		"aurora": handCommand("aurora"), "sailfish": handCommand("sailfish"),
	}
	command, ok := commands[args[0]]
	if !ok {
		fmt.Fprintln(os.Stderr, usage)
		return 2
	}
	err := command(args[1:])
	var u usageError
	if errors.As(err, &u) {
		fmt.Fprintln(os.Stderr, "stores:", err)
		fmt.Fprintln(os.Stderr, usage)
		return 2
	}
	if err != nil {
		fmt.Fprintln(os.Stderr, "stores "+args[0]+":", err)
		return 1
	}
	return 0
}

// usageError is a wrong command line, which prints the usage.
type usageError string

func (u usageError) Error() string { return string(u) }

// flags is a subcommand's flag set, which reports a wrong flag as a usage error.
func flags(name string) *flag.FlagSet {
	fs := flag.NewFlagSet(name, flag.ContinueOnError)
	fs.SetOutput(os.Stderr)
	return fs
}

func parse(fs *flag.FlagSet, args []string) error {
	if err := fs.Parse(args); err != nil {
		return usageError(err.Error())
	}
	return nil
}

func checkCommand(args []string) error {
	fs := flags("check")
	root := fs.String("root", ".", "the repository")
	if err := parse(fs, args); err != nil {
		return err
	}
	problems, notes := checkAll(*root)
	for _, n := range notes {
		fmt.Println("note:", n)
	}
	if len(problems) > 0 {
		return errors.New("the store pages have problems:\n  " + strings.Join(problems, "\n  "))
	}
	fmt.Println("the store pages fit every store")
	return nil
}

// env returns the environment variable, or an error naming it.
func env(name string) (string, error) {
	v := os.Getenv(name)
	if v == "" {
		return "", fmt.Errorf("%s is not set", name)
	}
	return v, nil
}

// settingCommand tells a workflow whether this release reaches STORE and
// whether it writes there, before the job fetches what it would send.
func settingCommand(args []string) error {
	fs := flags("setting")
	root := fs.String("root", ".", "the repository")
	if err := parse(fs, args); err != nil {
		return err
	}
	if fs.NArg() != 1 || !slices.Contains(storeNames, fs.Arg(0)) {
		return usageError("setting takes one store: " + strings.Join(storeNames, ", "))
	}
	c, err := storeSetting(*root, fs.Arg(0))
	if err != nil {
		return err
	}
	enabled := !leftOut(c, fs.Arg(0), "")
	out := fmt.Sprintf("enabled=%t\nwrite=%t\n", enabled, enabled && c.Write)
	fmt.Print(out)
	if file := os.Getenv("GITHUB_OUTPUT"); file != "" {
		f, err := os.OpenFile(file, os.O_APPEND|os.O_WRONLY, 0)
		if err != nil {
			return err
		}
		if _, err := f.WriteString(out); err != nil {
			_ = f.Close()
			return err
		}
		return f.Close()
	}
	return nil
}
