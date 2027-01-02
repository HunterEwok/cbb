#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# Runs a command on a local network, for tests in which two services find
# each other:
#
#   sh tools/lan/lan.sh COMMAND [ARG...]
#
# A computer with a private address has one, and the command just runs. In a
# container without it the command gets a network of its own, with the address
# 192.168.77.2 and no way out. That takes iproute2 and util-linux, and root or
# user namespaces.
set -eu

[ $# -gt 0 ] || { echo "usage: lan.sh COMMAND [ARG...]" >&2; exit 2; }

if [ "$1" = --inside ]; then # by itself, in the new network
	shift
	ip link add lan0 type veth peer name lan1
	ip address add 192.168.77.2/24 dev lan0
	for link in lo lan0 lan1; do ip link set "$link" up; done
	exec "$@"
fi

private='inet (10\.|192\.168\.|172\.(1[6-9]|2[0-9]|3[01])\.)'
command -v ip >/dev/null || { echo "lan.sh: needs ip, of the package iproute2" >&2; exit 1; }
if ip -4 -o address show up | grep -Eq "$private"; then
	exec "$@"
fi
echo "lan.sh: no local network here: the command gets one of its own" >&2
own=-n
[ "$(id -u)" = 0 ] || own=-rn
exec unshare "$own" sh "$0" --inside "$@"
