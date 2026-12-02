// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// What another app shares or drops (common/Share.ets): the name a file takes
// in the app's folder is never a path.

import { describe, expect, it } from '@ohos/hypium';
import { nameOf } from '../../../main/ets/common/Share';

export default function shareTest() {
  describe('share', () => {
    it('names_a_file_by_the_last_part_of_its_path', 0, () => {
      expect(nameOf('file://docs/data/storage/el2/base/a/trip%20notes.txt', [])).assertEqual('trip notes.txt');
    });
    it('never_makes_a_path_of_a_name', 0, () => {
      expect(nameOf('file://app/a/b/..%2F..%2Ffiles%2Fgroup.cbor', [])).assertEqual('group.cbor');
      expect(nameOf('file://app/a/..', [])).assertEqual('file-1');
      expect(nameOf('file://app/a/%2E%2E', [])).assertEqual('file-1');
      expect(nameOf('file://app/a/x%5C..%5Cy', [])).assertEqual('y');
      expect(nameOf('file://app/a/bad%0Aname', [])).assertEqual('file-1');
      expect(nameOf('file://app/a/%E0%A4%A', [])).assertEqual('file-1');
      expect(nameOf('file://app/a/', [])).assertEqual('file-1');
    });
    it('gives_each_file_a_name_of_its_own', 0, () => {
      expect(nameOf('file://app/a/x.txt', ['x.txt'])).assertEqual('file-2');
      expect(nameOf('file://app/b/x.txt', ['x.txt', 'file-2'])).assertEqual('file-3');
    });
  });
}
