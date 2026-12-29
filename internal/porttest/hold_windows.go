// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package porttest

import "errors"

// Windows has no such pair of sockets, and the servers that need one do not
// run there.
func hold(int, int) (func(), error) { return nil, errors.ErrUnsupported }
