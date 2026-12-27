# shellcheck shell=sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# The hidden accounts of the services on a Mac, sourced by their installers.

# account NAME GROUP_TITLE TITLE makes the hidden user and group NAME, unless
# they are there.
account() {
	if ! dscl . -read "/Groups/$1" >/dev/null 2>&1; then
		# A free ID below 500, so the account stays hidden.
		id=$(dscl . -list /Groups PrimaryGroupID | awk '{print $2}' | sort -n | awk 'BEGIN{n=300} $1==n{n++} END{print n}')
		dscl . -create "/Groups/$1" PrimaryGroupID "$id"
		dscl . -create "/Groups/$1" RealName "$2"
	fi
	gid=$(dscl . -read "/Groups/$1" PrimaryGroupID | awk '{print $2}')
	if ! dscl . -read "/Users/$1" >/dev/null 2>&1; then
		uid=$(dscl . -list /Users UniqueID | awk '{print $2}' | sort -n | awk -v n="$gid" '$1==n{n++} END{print n}')
		dscl . -create "/Users/$1" UniqueID "$uid"
		dscl . -create "/Users/$1" PrimaryGroupID "$gid"
		dscl . -create "/Users/$1" UserShell /usr/bin/false
		dscl . -create "/Users/$1" NFSHomeDirectory /var/empty
		dscl . -create "/Users/$1" RealName "$3"
		dscl . -create "/Users/$1" IsHidden 1
	fi
}
