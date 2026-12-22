// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Package service holds the tests that run the cbb service, the Rust
// member/ crate's program, with the Go helper cbb-helper as its child: they
// start one service on this computer, in no group or as the host of the
// ready-made test group (CBB_TEST_GROUP), and check what it does through
// its control sockets.
package service
