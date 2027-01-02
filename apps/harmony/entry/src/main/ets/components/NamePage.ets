// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Naming a new collection (of one device, or empty) or renaming one. A name
// has at most 64 bytes (docs/apps.md); the core refuses a longer one.

import { app } from '../model/AppModel';
import { places } from '../model/Places';
import { NoteLine, PageTitle } from './Common';

@ComponentV2
export struct NamePage {
  @Param @Require collection: string = '';
  @Param @Require device: string = '';
  // The name it has.
  @Param @Require now: string = '';
  @Local name: string = '';

  aboutToAppear(): void {
    this.name = this.now;
  }

  async save(): Promise<void> {
    const name = this.name.trim();
    if (name.length === 0) {
      return;
    }
    const op: Record<string, Object> = this.collection.length === 0 ?
      { 'op': 'new', 'name': name, 'devices': this.device.length > 0 ? [this.device] : ([] as string[]) } :
      { 'op': 'rename', 'collection': this.collection, 'name': name };
    if (await app.arrange(op)) {
      places.back();
    }
  }

  build() {
    Column({ space: 16 }) {
      PageTitle({ title: this.collection.length === 0 ? $r('app.string.collection_new') : $r('app.string.arrange_rename'),
        back: () => {
          places.back();
        } })
      TextInput({ text: this.name, placeholder: $r('app.string.collection_name_hint') })
        .maxLength(64)
        .defaultFocus(true)
        .onChange((v: string) => {
          this.name = v;
        })
        .onSubmit(() => {
          this.save();
        })
      Button($r('app.string.done'), { type: ButtonType.Capsule })
        .width('100%')
        .enabled(this.name.trim().length > 0)
        .onClick(() => {
          this.save();
        })
      NoteLine({ text: app.message, failed: app.failed })
    }
    .padding(24)
    .alignItems(HorizontalAlign.Start)
    .width('100%')
    .height('100%')
    .backgroundColor($r('app.color.background'))
  }
}
