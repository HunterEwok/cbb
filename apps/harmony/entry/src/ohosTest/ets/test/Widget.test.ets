// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The home-screen widget (common/Widgets.ets): a tap that turns sync off
// counts only with the token the app's own widgets carry.

import { describe, expect, it } from '@ohos/hypium';
import { sameToken } from '../../../main/ets/common/Widgets';

export default function widgetTest() {
  describe('widget', () => {
    it('turns_sync_off_only_for_its_own_widget', 0, () => {
      expect(sameToken('5f0c', '5f0c')).assertTrue();
      expect(sameToken('5f0c', '5f0d')).assertFalse();
      expect(sameToken('5f0c', '')).assertFalse();
      expect(sameToken('', '')).assertFalse();
    });
  });
}
