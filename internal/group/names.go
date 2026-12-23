// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Package group holds what Go's parts share about a device of a cbb group:
// its keys in the TPM or the Secure Enclave (keys.go), and the names its key
// store and system take. The group's state itself is the Rust core's.
package group

// Where a device's keys live (docs/protocol.md, section 17): in a file,
// which a thief with the device can copy, or in hardware that never lets
// them out (the Secure Enclave, the Android Keystore, a TPM), and proven
// there when the root checked an attestation of the key; rootless for a
// rootless install, whose keys are in a file that every program of its
// user may read (D-79).
const (
	StoreFile     = "file"
	StoreHardware = "hardware"
	StoreProven   = "proven"
	StoreRootless = "rootless"
)

// Operating systems in hellos and device statements: what the device
// runs, shown and never trusted for anything else.
const (
	OSLinux     = "linux"
	OSWindows   = "windows"
	OSMacOS     = "macos"
	OSiOS       = "ios"
	OSAndroid   = "android"
	OSAurora    = "aurora"
	OSSailfish  = "sailfish"
	OSHarmonyOS = "harmonyos"
	OSWatchOS   = "watchos"
	OSWearOS    = "wearos"
	OSNone      = "none" // firmware without an operating system
)
