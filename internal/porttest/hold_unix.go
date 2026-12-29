// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//go:build unix

package porttest

import (
	"syscall"

	"golang.org/x/sys/unix"
)

func hold(port, n int) (func(), error) {
	var held []int
	release := func() {
		for _, fd := range held {
			_ = unix.Close(fd)
		}
	}
	for p := port; p < port+n; p++ {
		fd, err := socket()
		if err != nil {
			release()
			return nil, err
		}
		held = append(held, fd)
		// On every address: BSD lets a listener open beside this socket only at
		// another one.
		if err = unix.Bind(fd, &unix.SockaddrInet4{Port: p}); err == nil {
			// Not before the bind, which would take a port that another holds.
			err = unix.SetsockoptInt(fd, unix.SOL_SOCKET, unix.SO_REUSEADDR, 1)
		}
		if err != nil {
			release()
			return nil, err
		}
	}
	return release, nil
}

// socket makes a socket that no program started meanwhile inherits.
func socket() (int, error) {
	syscall.ForkLock.RLock()
	defer syscall.ForkLock.RUnlock()
	fd, err := unix.Socket(unix.AF_INET, unix.SOCK_STREAM, 0)
	if err == nil {
		unix.CloseOnExec(fd)
	}
	return fd, err
}
