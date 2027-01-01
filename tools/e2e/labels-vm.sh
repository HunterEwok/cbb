#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# tools/e2e/labels.sh on Fedora booted in QEMU, whose SELinux enforces the
# targeted policy, which no runner of CI has:
#
#   sh tools/e2e/labels-vm.sh path/to/cbb [work]    # cbb-helper beside it
#
# The image is kept in the work folder. Needs qemu-system-x86_64, qemu-img,
# genisoimage and ssh; without KVM it takes about ten times as long.
set -eu

cd "$(dirname "$0")/../.."
bin=$1
work=${2:-${TMPDIR:-/tmp}/cbb-labels-vm}
name=Fedora-Cloud-Base-Generic-43-1.6.x86_64.qcow2
sum=846574c8a97cd2d8dc1f231062d73107cc85cbbbda56335e264a46e3a6c8ab2f

mkdir -p "$work"
img=$work/$name
if ! echo "$sum  $img" | sha256sum -c --quiet >/dev/null 2>&1; then
	curl -fsSL --retry 3 -o "$img" "https://download.fedoraproject.org/pub/fedora/linux/releases/43/Cloud/x86_64/images/$name"
	echo "$sum  $img" | sha256sum -c --quiet
fi
run=$(mktemp -d "$work/run.XXXXXX")
cleanup() {
	[ ! -f "$run/pid" ] || kill "$(cat "$run/pid")" 2>/dev/null || true
	rm -rf "$run"
}
trap cleanup EXIT

# The machine is made anew each time, with a key that only this run has.
ssh-keygen -q -t ed25519 -N '' -f "$run/key"
mkdir "$run/seed"
echo "instance-id: cbb-labels" >"$run/seed/meta-data"
cat >"$run/seed/user-data" <<EOF
#cloud-config
disable_root: false
users:
  - name: root
    ssh_authorized_keys: ["$(cat "$run/key.pub")"]
EOF
genisoimage -quiet -output "$run/seed.iso" -volid cidata -joliet -rock "$run/seed"
qemu-img create -q -f qcow2 -b "$(realpath "$img")" -F qcow2 "$run/disk.qcow2"
qemu-system-x86_64 -machine q35 -accel kvm -accel tcg,thread=multi -cpu max -smp 2 -m 2048 \
	-display none -daemonize -pidfile "$run/pid" -serial "file:$run/console.log" \
	-drive "file=$run/disk.qcow2,if=virtio,cache=unsafe" \
	-drive "file=$run/seed.iso,if=virtio,format=raw,readonly=on" \
	-netdev user,id=net,hostfwd=tcp:127.0.0.1:2223-:22 -device virtio-net-pci,netdev=net
vm() {
	ssh -i "$run/key" -p 2223 -o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null \
		-o LogLevel=ERROR -o ConnectTimeout=20 root@127.0.0.1 "$@"
}
i=0
until vm true 2>/dev/null; do
	i=$((i + 1))
	if [ $i -gt 90 ]; then
		echo "Fedora did not answer on SSH; its console:" >&2
		cat "$run/console.log" >&2
		exit 1
	fi
	sleep 2
done
vm 'rpm -q polkit tmux >/dev/null || dnf -qy install polkit tmux'
tar -cf - packaging tools/e2e -C "$(dirname "$bin")" cbb cbb-helper | vm 'mkdir -p /root/cbb && tar -C /root/cbb -xf - --no-same-owner'
vm 'cd /root/cbb && mkdir bin && mv cbb cbb-helper bin && sh tools/e2e/labels.sh bin/cbb'
