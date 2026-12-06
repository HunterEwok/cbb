#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok
#
# Runs on the maintainer's backup computer, outside cbb.tools
# (docs/maintainers/server.md, "Backups"): pulls the server's nightly folder,
# /var/backups/cbb, read-only as the user cbb-backup, and keeps it with
# restic (7 daily, 4 weekly and 6 monthly copies). On Sundays it also reads
# a tenth of the stored data back and restores one file from the newest
# copy, so that a broken archive or password shows long before it is
# needed. It says nothing while all is well; a failure goes to the system
# log and, through cbb-alert.sh, to the maintainer's Telegram chat.
#
# Its settings come from /etc/cbb/backup.env (CBB_BACKUP_ENV), readable by
# root only:
#   CBB_BACKUP_DIR    where the pulled folder, restic's repository and its
#                     cache live (required)
#   CBB_BACKUP_MOUNT  a mount point that must be open first, such as an
#                     encrypted disk unlocked by hand after a reboot
#   CBB_BACKUP_SERVER the server (cbb.tools), CBB_BACKUP_PORT its SSH port
#   CBB_BACKUP_KEY    the SSH key for cbb-backup (/root/.ssh/cbb-backup)
#   RESTIC_PASSWORD_FILE  restic's password (/root/.restic-cbb)
#   CBB_BACKUP_ALERT  cbb-alert.sh (/usr/local/lib/cbb/cbb-alert.sh), with
#                     CBB_ALERT_TOKEN, CBB_ALERT_CHAT and CBB_ALERT_LANG
set -u

ENV_FILE=${CBB_BACKUP_ENV:-/etc/cbb/backup.env}
if [ -r "$ENV_FILE" ]; then
	# shellcheck disable=SC1090 # the maintainer's own file
	. "$ENV_FILE"
fi
: "${CBB_BACKUP_DIR:?no CBB_BACKUP_DIR in $ENV_FILE}"
B=$CBB_BACKUP_DIR
SERVER=${CBB_BACKUP_SERVER:-cbb.tools}
ALERT=${CBB_BACKUP_ALERT:-/usr/local/lib/cbb/cbb-alert.sh}
export CBB_ALERT_TOKEN CBB_ALERT_CHAT CBB_ALERT_LANG
export RESTIC_REPOSITORY="$B/cbb-restic" RESTIC_CACHE_DIR="$B/cache"
export RESTIC_PASSWORD_FILE="${RESTIC_PASSWORD_FILE:-/root/.restic-cbb}"
err=$(mktemp)
trap 'rm -f "$err"' EXIT

# fail KEY sends the alert KEY of site/deploy/l10n with the last line the
# failed step wrote, and stops.
fail() {
	detail=$(tail -n 1 "$err" 2>/dev/null)
	logger -t cbb-backup -- "$1: $detail" 2>/dev/null || true
	printf '%s\n' "$detail" | "$ALERT" -title "$1"
	exit 1
}

if [ -n "${CBB_BACKUP_MOUNT:-}" ] && ! grep -q " ${CBB_BACKUP_MOUNT%/} " /proc/mounts; then
	: >"$err"
	fail backup.locked
fi
mkdir -p "$B/cbb-pull" "$B/cache"
rsync -a --delete -e "ssh -i ${CBB_BACKUP_KEY:-/root/.ssh/cbb-backup} -p ${CBB_BACKUP_PORT:-22}" \
	"cbb-backup@$SERVER:/" "$B/cbb-pull/" 2>"$err" </dev/null || fail backup.pull
stamp=$(cat "$B/cbb-pull/stamp" 2>/dev/null || echo 0)
if [ $(($(date +%s) - stamp)) -ge 108000 ]; then
	: >"$err"
	fail backup.old
fi
restic backup --host "$SERVER" --tag nightly -q "$B/cbb-pull" 2>"$err" || fail backup.store
restic forget --host "$SERVER" --keep-daily 7 --keep-weekly 4 --keep-monthly 6 --prune -q 2>"$err" ||
	fail backup.forget
if [ "$(date +%u)" = 7 ]; then
	restic check -q --read-data-subset=10% 2>"$err" || fail backup.check
	rm -rf "$B/test"
	restic restore latest -q --target "$B/test" --include "$B/cbb-pull/stamp" 2>"$err" || fail backup.restore
	if [ "$(cat "$B/test$B/cbb-pull/stamp" 2>/dev/null)" != "$stamp" ]; then
		: >"$err"
		fail backup.differs
	fi
	rm -rf "$B/test"
fi
logger -t cbb-backup "done" 2>/dev/null || true
