#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok
#
# Puts what a restore of cbb.tools needs into /var/backups/cbb
# (docs/maintainers/server.md, "Backups"): a dump of every PostgreSQL
# database and its roles, the server's own files, and the lists of packages
# and enabled units to install again. cbb-backup.service runs it as
# /usr/local/lib/cbb/cbb-backup-prepare.sh every night; the backup
# computer then pulls the folder read-only as the user cbb-backup and keeps
# it with restic (site/deploy/cbb-backup-pull.sh). The folder is replaced
# whole, so a run cut short leaves the previous copy as it was.
set -eu

out=/var/backups/cbb
tmp=$out.new
rm -rf "$tmp"
install -d -m 750 -o root -g cbb-backup "$tmp"
cd /tmp
# Root writes the dumps; postgres only reads the databases.
# shellcheck disable=SC2024
sudo -u postgres pg_dumpall --globals-only >"$tmp/pg-globals.sql"
# The list goes to a file first, so that a failed psql stops the run; a
# server with no database of its own is a failure too.
# shellcheck disable=SC2024
sudo -u postgres psql -XAtc "SELECT datname FROM pg_database WHERE NOT datistemplate AND datname <> 'postgres'" >"$tmp/databases.txt"
[ -s "$tmp/databases.txt" ] || {
	echo "cbb-backup: PostgreSQL lists no database" >&2
	exit 1
}
while IFS= read -r db; do
	# shellcheck disable=SC2024
	sudo -u postgres pg_dump -Fc "$db" >"$tmp/$db.dump"
done <"$tmp/databases.txt"
# The release mirror comes back from the releases themselves. tar's 1 means
# a file changed while it read it: still a good copy.
rc=0
tar -C / -cf "$tmp/files.tar" --ignore-failed-read \
	--exclude=srv/dl.cbb.tools --exclude=root/.cache \
	etc root home opt srv usr/local var/spool/cron var/lib/private \
	var/lib/systemd/credential.secret 2>"$tmp/tar-warnings.txt" || rc=$?
[ "$rc" -le 1 ]
apt-mark showmanual >"$tmp/packages-manual.txt"
dpkg --get-selections >"$tmp/packages-all.txt"
systemctl list-unit-files --state=enabled --no-legend >"$tmp/units-enabled.txt"
date -u +%s >"$tmp/stamp"
chgrp -R cbb-backup "$tmp"
chmod -R g+rX,o-rwx "$tmp"
rm -rf "$out"
mv "$tmp" "$out"
