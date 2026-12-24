// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"bytes"
	"errors"
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"strings"

	"golang.org/x/sys/unix"
)

const deniedText = "No permission to use the service: add your user to the cbb group and log in again."

// userConfirms: the service has polkit confirm admin actions on Linux.
const userConfirms = true

func hideWindow(*exec.Cmd) {}

// runAdmin runs cbb through pkexec, which asks for the password in the
// desktop's own dialog; pkexec passes the arguments as they are, without a
// shell, and clears the environment, so CBB_DEBUG goes through env. input,
// unless empty, is cbb's standard input.
func runAdmin(args []string, input string, details bool) error {
	cbb := cbbPath()
	if cbb == "" {
		return &adminError{msg: "cbb is not installed where the installer puts it, owned by root: install it again, or run the command with sudo in a terminal.",
			detail: "sudo cbb " + strings.Join(args, " ") + "; none of " + strings.Join(cbbPlaces, ", ") + " is a file that root owns and only root may change"}
	}
	pkexec, err := pkexecPath(pkexecPlaces)
	if err != nil {
		// The text is one the window translates; the command goes to the
		// details, where no catalog has to match it.
		return &adminError{msg: "pkexec is not installed: run the command with sudo in a terminal instead.",
			detail: "sudo cbb " + strings.Join(args, " ") + "; " + err.Error()}
	}
	cmd := exec.Command(pkexec, pkexecArgs(cbb, args, details)...)
	if input != "" {
		cmd.Stdin = strings.NewReader(input)
	}
	var out bytes.Buffer
	cmd.Stdout, cmd.Stderr = &out, &out
	err = cmd.Run()
	var exit *exec.ExitError
	switch {
	case err == nil:
		return nil
	case errors.As(err, &exit) && exit.ExitCode() == 126:
		// pkexec: the user dismissed the dialog.
		return errCancelled
	case errors.As(err, &exit) && exit.ExitCode() == 127 && out.Len() == 0:
		return &adminError{msg: "Not authorized to run cbb as the administrator.", detail: err.Error()}
	case errors.As(err, &exit):
		return cbbExit(exit.ExitCode(), out.String(), err.Error())
	}
	return cbbFailed(out.String(), err.Error())
}

func pkexecArgs(cbb string, args []string, details bool) []string {
	// pkexec clears the environment; env puts back what cbb reads.
	var a []string
	if l := langEnv(); l != "" || details {
		a = append(a, "/usr/bin/env")
		if l != "" {
			a = append(a, l)
		}
		if details {
			a = append(a, "CBB_DEBUG=1")
		}
	}
	return append(append(a, cbb), args...)
}

// cbbPath is where the installer puts cbb (/opt/cbb on
// SteamOS), the first of them that root owns and only root may change;
// pkexec runs it as root, so cbb is never taken from PATH, where the user's
// own programs come first. It is "" when there is none: a cbb that root
// does not own is never run as root.
func cbbPath() string {
	for _, p := range cbbPlaces {
		if rootOnly(p) {
			return p
		}
	}
	return ""
}

var cbbPlaces = []string{"/usr/local/bin/cbb", "/opt/cbb/bin/cbb"}

// rootOnly tells whether p and the directories above it are owned by root
// and writable by no one else, so that no other user could have put or
// swapped what pkexec runs.
func rootOnly(p string) bool {
	fi, err := os.Stat(p)
	if err != nil || !fi.Mode().IsRegular() {
		return false
	}
	for {
		var st unix.Stat_t
		if unix.Stat(p, &st) != nil || st.Uid != 0 || st.Mode&0o022 != 0 {
			return false
		}
		up := filepath.Dir(p)
		if up == p {
			return true
		}
		p = up
	}
}

// pkexecPlaces are where the system keeps pkexec.
var pkexecPlaces = []string{"/usr/bin/pkexec", "/bin/pkexec"}

// pkexecPath is pkexec from the system's own folders, never from PATH,
// where a program of the user could stand in for it and see the password.
func pkexecPath(places []string) (string, error) {
	for _, p := range places {
		if fi, err := os.Stat(p); err == nil && fi.Mode().IsRegular() {
			return p, nil
		}
	}
	return "", fmt.Errorf("none of %s", strings.Join(places, ", "))
}
