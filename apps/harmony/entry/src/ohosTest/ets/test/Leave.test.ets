// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Leaving the group on this phone (core/Membership.ets): what goes.

import { describe, expect, it } from '@ohos/hypium';
import { leaveFiles } from '../../../main/ets/core/Membership';

export default function leaveTest() {
  describe('leave', () => {
    it('deletes_the_received_files_and_the_share_queue', 0, () => {
      const files = leaveFiles();
      expect(files.includes('received')).assertTrue();
      expect(files.includes('share-queue')).assertTrue();
      expect(files.includes('group.cbor')).assertTrue();
      expect(files[files.length - 1]).assertEqual('member.json');
    });
  });
}
