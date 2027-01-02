// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The lock over the app until the person entered it (model/Entry.ets).

import { t } from '../core/Text';
import { entry } from '../model/Entry';
import { Look, WideButton } from './ScreenParts';

@ComponentV2
export struct LockView {
  build() {
    Column({ space: 24 }) {
      Text('🔒').fontSize(36).accessibilityLevel('no')
      Column() {
        WideButton({
          label: t('unlock'), look: Look.ACCENT, tag: 'unlock', press: () => {
            entry.enter();
          }
        })
      }
      .width(220)
    }
    .justifyContent(FlexAlign.Center)
    .width('100%')
    .height('100%')
    .backgroundColor($r('app.color.background'))
  }
}
