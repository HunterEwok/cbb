// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The app's side of the app API (core/Engine.ets, model/Member.ets): device
// IDs in hex, the engine's errors as failures to show, its devices and key
// levels as the pages read them, and the pages' changes of the tiles as
// the engine takes them, through the messages' own encoding.

import { describe, expect, it } from '@ohos/hypium';
import { cbb } from '../../../main/ets/api/cbb';
import { failureOf, hex, unhex } from '../../../main/ets/core/Engine';
import { t } from '../../../main/ets/core/Text';
import { arrangeOf, deviceOf, levelName, levelOf } from '../../../main/ets/model/Member';

// The change as it reaches the engine: encoded and decoded again.
function wire(op: Record<string, Object>): cbb.api.v1.DevicesArrange {
  return cbb.api.v1.DevicesArrange.decode(cbb.api.v1.DevicesArrange.encode(arrangeOf(op)).finish());
}

export default function apiTest() {
  describe('api', () => {
    it('names_devices_in_hex', 0, () => {
      expect(hex(new Uint8Array([0, 1, 0xab, 0xff]))).assertEqual('0001abff');
      expect(hex(undefined)).assertEqual('');
      expect(hex(null)).assertEqual('');
      expect(hex(unhex('00ff10ab'))).assertEqual('00ff10ab');
      // A bad digit ends the bytes there.
      expect(hex(unhex('00zz11'))).assertEqual('00');
      expect(unhex('abc').length).assertEqual(1);
    });

    it('shows_the_engines_errors', 0, () => {
      const f = failureOf({ code: 'group/not_admin', kind: cbb.api.v1.Error.Kind.REFUSED, message: 'Only an admin can.',
        details: 'the key is a member\'s' }, 'manage');
      // The app's own words by the code; the engine's English in the details.
      expect(f.message).assertEqual(t('error_generic'));
      expect(f.details).assertEqual('manage: group/not_admin (REFUSED)\nOnly an admin can.\nthe key is a member\'s');
      const bare = failureOf({}, 'call');
      expect(bare.message).assertEqual('This build of CBB is broken.');
      expect(bare.details).assertEqual('call:  (KIND_UNSPECIFIED)');
    });

    it('reads_the_engines_devices', 0, () => {
      const phone = deviceOf({
        id: new Uint8Array([1, 2]), name: 'Pura', displayName: '', kind: cbb.api.v1.DeviceKind.PHONE, os: 'harmonyos',
        online: true, self: true, standing: { muted: true }, caps: ['paste']
      });
      expect(phone.id).assertEqual('0102');
      expect(phone.name).assertEqual('Pura');
      expect(phone.role).assertEqual('phone');
      expect(phone.self).assertTrue();
      expect(phone.muted).assertTrue();
      expect(phone.listed).assertTrue();
      const computer = deviceOf({ id: new Uint8Array([3]), name: 'mac', displayName: 'Work', kind: cbb.api.v1.DeviceKind.COMPUTER,
        unlisted: true, root: true });
      expect(computer.name).assertEqual('Work');
      expect(computer.role).assertEqual('member');
      expect(computer.root).assertTrue();
      expect(computer.listed).assertFalse();
      expect(deviceOf({ kind: cbb.api.v1.DeviceKind.WATCH }).role).assertEqual('watch');
    });

    it('names_key_levels', 0, () => {
      for (const n of ['proven', 'hardware']) {
        expect(levelName(levelOf(n))).assertEqual(n);
      }
      // A key in a file is never an admin's: the level files is gone (D-151).
      expect(levelName(cbb.api.v1.KeyLevel.KEY_FILES)).assertEqual('hardware');
      expect(levelOf('files')).assertEqual(cbb.api.v1.KeyLevel.KEY_HARDWARE);
      expect(levelName(undefined)).assertEqual('hardware');
    });

    it('arranges_tiles_as_the_engine_takes_them', 0, () => {
      const move = wire({ 'op': 'move', 'item': { 'device': '0a0b' } as Record<string, Object>,
        'before': { 'collection': 'c1' } as Record<string, Object> } as Record<string, Object>);
      expect(move.op).assertEqual('move');
      expect(hex(move.move?.item?.device)).assertEqual('0a0b');
      expect(move.move?.before?.collection?.id).assertEqual('c1');
      const last = wire({ 'op': 'move', 'item': { 'collection': 'c2' } as Record<string, Object> } as Record<string, Object>);
      expect(last.move?.item?.collection?.id).assertEqual('c2');
      expect(last.move?.before === null || last.move?.before === undefined).assertTrue();
      expect(hex(wire({ 'op': 'into', 'device': '01', 'collection': 'c' } as Record<string, Object>).into?.device)).assertEqual('01');
      expect(hex(wire({ 'op': 'out', 'device': '02' } as Record<string, Object>).out?.device)).assertEqual('02');
      const made = wire({ 'op': 'new', 'name': 'Desk', 'devices': ['03', '04'] } as Record<string, Object>);
      expect(made.new?.name).assertEqual('Desk');
      expect((made.new?.devices ?? []).map((d: Uint8Array) => hex(d)).join(',')).assertEqual('03,04');
      expect(wire({ 'op': 'rename', 'collection': 'c', 'name': 'Home' } as Record<string, Object>).rename?.name).assertEqual('Home');
      expect(wire({ 'op': 'ungroup', 'collection': 'c' } as Record<string, Object>).ungroup?.collection).assertEqual('c');
      expect(wire({ 'op': 'reset' } as Record<string, Object>).op).assertEqual('reset');
    });
  });
}
