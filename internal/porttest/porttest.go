// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Package porttest keeps ports for the servers that tests start and that do
// not say which port they took. A port that is only found free goes to the
// next connection or listener of another test.
package porttest

import (
	"errors"
	"math/rand/v2"
)

// Hold keeps n ports in a row of 127.0.0.1 until release is called, and
// returns the first. Sockets that do not listen have them. A server's
// listener may open beside such a socket, since both allow it; another
// holder may not. Whoever dials a port before its server listens, or after
// it, hears that nobody is there.
//
// The ports are below those that the systems give to connections and to
// listeners that name none.
func Hold(n int) (port int, release func(), err error) {
	for range 1000 {
		port := 20000 + rand.IntN(10000-n)
		if release, err := hold(port, n); err == nil {
			return port, release, nil
		}
	}
	return 0, nil, errors.New("no free ports")
}
