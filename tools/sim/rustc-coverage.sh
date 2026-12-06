#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# A rustc wrapper (RUSTC_WRAPPER) for tools/sim/measure.sh: it measures
# coverage, branches too, in the core alone and leaves the libraries
# under it as they are, which keeps a measured run of the simulator a few
# times faster (rustc-sancov.sh says why).
rustc=$1
shift
case " $* " in
*" --crate-name cbb_core "*)
	exec "$rustc" "$@" -C instrument-coverage -Z coverage-options=branch
	;;
esac
exec "$rustc" "$@"
