#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok
#
# Monit's check of the services on cbb.tools (site/deploy/monit-cbb.conf),
# run as /usr/local/lib/cbb/cbb-units.sh: names every unit of cbb-* and
# nginx that failed, the last run of a timer's service included, and every
# enabled cbb-* service and nginx that is not running, and exits 1 when
# there is one. Nothing to list: a service installed and enabled is watched.
set -eu

bad=$(systemctl list-units --state=failed --plain --no-legend 'cbb-*' nginx.service | awk '{ print $1 " failed" }')
for u in nginx.service $(systemctl list-unit-files --state=enabled --plain --no-legend 'cbb-*.service' | awk '$1 !~ /@/ { print $1 }'); do
	systemctl is-active --quiet "$u" || bad=$(printf '%s\n%s' "$bad" "$u stopped")
done
bad=$(printf '%s\n' "$bad" | sed '/^$/d' | sort -u)
if [ -n "$bad" ]; then
	echo "$bad"
	exit 1
fi
echo "all running"
