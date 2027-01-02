// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The names of the files that go to other devices (core/FileNames.ets,
// model/Outbox.ets): every system takes them, and none is a path.

import { describe, expect, it } from '@ohos/hypium';
import { cleanName, fitsPath, freeName } from '../../../main/ets/core/FileNames';
import { foreign, Source } from '../../../main/ets/model/Outbox';

function named(uri: string): string {
  return cleanName(new Source(uri).name());
}

export default function shareTest() {
  describe('share', () => {
    it('names_a_file_by_the_last_part_of_its_path', 0, () => {
      expect(named('file://docs/data/storage/el2/base/a/trip%20notes.txt')).assertEqual('trip notes.txt');
    });
    it('never_makes_a_path_of_a_name', 0, () => {
      expect(named('file://app/a/b/..%2F..%2Ffiles%2Fgroup.cbor')).assertEqual('.._.._files_group.cbor');
      expect(named('file://app/a/..')).assertEqual('_');
      expect(named('file://app/a/%2E%2E')).assertEqual('_');
      expect(named('file://app/a/x%5C..%5Cy')).assertEqual('x_.._y');
      expect(named('file://app/a/bad%0Aname')).assertEqual('bad_name');
      expect(named('file://app/a/%E0%A4%A')).assertEqual('%E0%A4%A');
      expect(named('file://app/a/')).assertEqual('_');
    });
    it('gives_each_file_a_name_of_its_own', 0, () => {
      const taken: Set<string> = new Set();
      expect(freeName('x.txt', taken)).assertEqual('x.txt');
      expect(freeName('X.TXT', taken)).assertEqual('X (2).TXT');
      expect(freeName('x.txt', taken)).assertEqual('x (3).txt');
      expect(freeName('.env', taken)).assertEqual('.env');
      expect(freeName('.env', taken)).assertEqual('.env (2)');
    });
    it('makes_names_that_every_system_takes', 0, () => {
      expect(cleanName('a:b*c?.txt')).assertEqual('a_b_c_.txt');
      expect(cleanName('con.txt')).assertEqual('con_.txt');
      expect(cleanName('LPT1')).assertEqual('LPT1_');
      expect(cleanName('console.txt')).assertEqual('console.txt');
      expect(cleanName('end.')).assertEqual('end._');
      expect(cleanName('end ')).assertEqual('end _');
      // At most 765 bytes, and no half of a character.
      expect(cleanName('\u044F'.repeat(400)).length).assertEqual(382);
      expect(fitsPath('a/'.repeat(8000) + 'b')).assertTrue();
      expect(fitsPath('a/'.repeat(9000) + 'b')).assertFalse();
    });
    it('sends_no_file_of_the_app_itself', 0, () => {
      expect(foreign('file://docs/storage/a.txt', 'tools.cbb.ark')).assertTrue();
      expect(foreign('file://tools.cbb.ark/data/storage/el2/base/files/member.json', 'tools.cbb.ark')).assertFalse();
      expect(foreign('/data/storage/el2/base/files/member.json', 'tools.cbb.ark')).assertFalse();
      expect(foreign('https://example.com/a.txt', 'tools.cbb.ark')).assertFalse();
    });
  });
}
