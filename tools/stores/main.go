// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Command stores sends a release to the app stores that have a publishing API,
// with the store pages kept in the repository (docs/maintainers/maintaining.md,
// "Publishing to the stores"):
//
//	stores check                          the store pages, without a network
//	stores play -key KEY.json [-track internal] PHONE.aab [WEAR.aab]
//	stores rustore [-check] [BUNDLE]
//	stores appgallery [-check] [-package ID] [-listing=false] [-submit=false] [PACKAGE]
//	stores appstore [-check] -version X.Y.Z -build N [-submit] [-release after-approval]
//
// A release leaves a store out when apps/stores-skip.txt at its tag names it
// (play, rustore, appgallery, harmony, appstore), or -skip does: the command
// then says so and ends without an error.
//
// Each store gets the bundle or build, the texts in every language the pages
// have, the pictures, the version's "What's new", and is asked to review the
// version where its API can. What only a person can do (first versions, forms,
// production on Google Play, RuStore's Aurora OS card, Jolla Harbour) stays in
// the stores' consoles. The keys come from the environment or a file, never
// from a flag's value, so they stay out of the process list.
package main

import (
	"errors"
	"flag"
	"fmt"
	"os"
	"path/filepath"
	"slices"
	"strings"
)

const usage = `usage:
  stores check [-root DIR]
  stores skipped [-root DIR] STORE   (prints yes or no; sets skipped=true|false in $GITHUB_OUTPUT)
  every store command also takes -skip STORE,... (and reads apps/stores-skip.txt)
  stores play -key KEY.json [-package ID] [-track internal] [-listing=false] [-root DIR] PHONE.aab [WEAR.aab]
  stores rustore [-check] [-package ID] [-root DIR] [BUNDLE]
  stores appgallery [-check] [-package ID] [-credentials FILE] [-listing=false] [-submit=false] [-root DIR] [PACKAGE]
  stores appstore [-check] [-bundle-id ID] -version X.Y.Z -build N [-submit] [-release after-approval|manual] [-root DIR]`

func main() {
	if len(os.Args) < 2 {
		fmt.Fprintln(os.Stderr, usage)
		os.Exit(2)
	}
	var err error
	switch os.Args[1] {
	case "check":
		err = checkCommand(os.Args[2:])
	case "skipped":
		err = skippedCommand(os.Args[2:])
	case "play":
		err = playCommand(os.Args[2:])
	case "rustore":
		err = rustoreCommand(os.Args[2:])
	case "appgallery":
		err = appgalleryCommand(os.Args[2:])
	case "appstore":
		err = appstoreCommand(os.Args[2:])
	default:
		fmt.Fprintln(os.Stderr, usage)
		os.Exit(2)
	}
	var u usageError
	if errors.As(err, &u) {
		fmt.Fprintln(os.Stderr, "stores:", err)
		fmt.Fprintln(os.Stderr, usage)
		os.Exit(2)
	}
	if err != nil {
		fmt.Fprintln(os.Stderr, "stores "+os.Args[1]+":", err)
		os.Exit(1)
	}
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
	problems := checkPages(*root)
	if _, err := readSkips(*root); err != nil {
		problems = append(problems, err.Error())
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

// skipFile lists the stores a release leaves out, one a line: the store's
// name, then why; # starts a comment. The release pull request edits it, so
// the tag's commit says which stores that release reaches.
const skipFile = "apps/stores-skip.txt"

// storeNames are the stores this tool reaches, as skipFile and -skip name them.
var storeNames = []string{"play", "rustore", "appgallery", "harmony", "appstore"}

// skipped tells whether this release leaves the store out, by skipFile or
// by -skip (a comma-separated list), and why.
func skipped(root, store, flagList string) (bool, string, error) {
	for _, s := range strings.Split(flagList, ",") {
		if strings.TrimSpace(s) == store {
			return true, "-skip " + flagList, nil
		}
	}
	list, err := readSkips(root)
	if err != nil {
		return false, "", err
	}
	why, ok := list[store]
	return ok, why, nil
}

// readSkips reads skipFile: store → why. No file leaves out nothing.
func readSkips(root string) (map[string]string, error) {
	data, err := os.ReadFile(filepath.Join(root, skipFile))
	if errors.Is(err, os.ErrNotExist) {
		return map[string]string{}, nil
	}
	if err != nil {
		return nil, err
	}
	out := map[string]string{}
	for i, l := range strings.Split(string(data), "\n") {
		l, _, _ = strings.Cut(l, "#")
		name, why, _ := strings.Cut(strings.TrimSpace(l), " ")
		if name == "" {
			continue
		}
		if !slices.Contains(storeNames, name) {
			return nil, fmt.Errorf("%s:%d: %q is no store; the stores are %s", skipFile, i+1, name, strings.Join(storeNames, ", "))
		}
		out[name] = strings.TrimSpace(why)
	}
	return out, nil
}

// skipNotice prints that the release leaves the store out, as a notice in GitHub Actions.
func skipNotice(store, why string) {
	msg := fmt.Sprintf("this release leaves out %s (%s)", store, why)
	if os.Getenv("GITHUB_ACTIONS") == "true" {
		fmt.Println("::notice::" + msg)
		return
	}
	fmt.Println(msg)
}

// skippedCommand tells a workflow whether this release leaves STORE out,
// before the job fetches what it would send.
func skippedCommand(args []string) error {
	fs := flags("skipped")
	root := fs.String("root", ".", "the repository")
	if err := parse(fs, args); err != nil {
		return err
	}
	if fs.NArg() != 1 || !slices.Contains(storeNames, fs.Arg(0)) {
		return usageError("skipped takes one store: " + strings.Join(storeNames, ", "))
	}
	out, err := leftOut(*root, fs.Arg(0), "")
	if err != nil {
		return err
	}
	answer := map[bool]string{true: "yes", false: "no"}[out]
	fmt.Println(answer)
	if file := os.Getenv("GITHUB_OUTPUT"); file != "" {
		f, err := os.OpenFile(file, os.O_APPEND|os.O_WRONLY, 0)
		if err != nil {
			return err
		}
		if _, err := fmt.Fprintf(f, "skipped=%t\n", out); err != nil {
			_ = f.Close()
			return err
		}
		return f.Close()
	}
	return nil
}

// leftOut checks skipFile and -skip for the store; true when the command ends here.
func leftOut(root, store, flagList string) (bool, error) {
	skip, why, err := skipped(root, store, flagList)
	if err != nil || !skip {
		return false, err
	}
	if why == "" {
		why = "no reason given"
	}
	skipNotice(store, why)
	return true, nil
}
