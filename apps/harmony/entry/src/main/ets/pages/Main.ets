// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The app's one window: Start without a group, else Home; the pages that open
// from them, one over another (model/Places.ets); and over it all what the
// shared logic opens (components/Covers.ets).

import { common } from '@kit.AbilityKit';
import { cbb } from '../api/cbb';
import { nameOf } from '../common/Devices';
import { unhex } from '../core/Engine';
import { Errors } from '../core/Errors';
import { GC, PS } from '../core/Screens';
import { t } from '../core/Text';
import { app } from '../model/AppModel';
import { entry } from '../model/Entry';
import { Device } from '../model/Member';
import { At, Places, places } from '../model/Places';
import { ArrangePage } from '../components/ArrangePage';
import { CollectionPage } from '../components/CollectionPage';
import { NoteLine, PageTitle } from '../components/Common';
import { CopiesForm } from '../components/CopiesForm';
import { coverBack, Covers } from '../components/Covers';
import { DeviceDetail } from '../components/DeviceDetail';
import { HomeView } from '../components/HomeView';
import { KeyboardPage } from '../components/KeyboardPage';
import { LockView } from '../components/LockView';
import { NamePage } from '../components/NamePage';
import { PasteForm } from '../components/PasteForm';
import { OverPage, Waiting, waitText } from '../components/ScreenParts';
import { SettingsBody, WhySection } from '../components/SettingsBody';
import { StartView } from '../components/StartView';

const MOMENT = cbb.api.v1.Screen.Wait.What.MOMENT;

// Pastes on a device (PS), and goes once it did.
@ComponentV2
struct PastePage {
  @Param @Require device: string = '';
  private readonly view: Object = new Object();

  aboutToAppear(): void {
    app.say('');
    app.screens.came({ screen: PS.screen, device: unhex(this.device) }, this.view);
  }

  aboutToDisappear(): void {
    app.screens.went(PS.screen, this.view);
  }

  screen(): cbb.api.v1.IScreen | undefined {
    return app.screens.get(PS.screen);
  }

  name(): string {
    const d = app.member.devices.find((x: Device) => x.id === this.device);
    return d === undefined ? '' : nameOf(d);
  }

  // The page goes only if it is there still: the person may have left it.
  ended(): void {
    if (this.screen()?.paste?.done === true) {
      places.back();
      app.say(t('pasted'));
    }
  }

  async paste(what: cbb.api.v1.ScreenPress.IPaste): Promise<void> {
    app.say('');
    await app.screens.press(PS.paste, PS.screen, { paste: what });
    this.ended();
  }

  async files(uris: string[], enter: boolean): Promise<void> {
    await app.pasteFiles(uris, enter);
    this.ended();
  }

  build() {
    OverPage({
      title: t('paste_on_title', this.name()), leave: t('cancel'), tag: 'PS.close', left: () => {
        places.back();
      }
    }) {
      if (this.screen() === undefined) {
        Waiting({ text: waitText(MOMENT) })
      } else {
        NoteLine({ text: app.message, failed: app.failed })
        PasteForm({
          screen: this.screen() as cbb.api.v1.IScreen, device: this.name(), problem: app.problem(this.screen()), busy: app.busy,
          paste: (what: cbb.api.v1.ScreenPress.IPaste) => {
            this.paste(what);
          },
          files: (uris: string[], enter: boolean) => {
            this.files(uris, enter);
          }
        })
      }
    }
  }
}

// Which devices keep a copy of the group (GC).
@ComponentV2
struct CopiesPage {
  private readonly view: Object = new Object();

  aboutToAppear(): void {
    app.screens.came({ screen: GC.screen }, this.view);
  }

  aboutToDisappear(): void {
    app.screens.went(GC.screen, this.view);
  }

  screen(): cbb.api.v1.IScreen | undefined {
    return app.screens.get(GC.screen);
  }

  build() {
    OverPage({
      title: t('copy_group'), leave: t('close'), tag: 'GC.close', left: () => {
        places.back();
      }
    }) {
      if (this.screen() === undefined) {
        Waiting({ text: waitText(MOMENT) })
      } else {
        CopiesForm({
          screen: this.screen() as cbb.api.v1.IScreen, problem: app.problem(this.screen()),
          press: (name: string, given?: cbb.api.v1.IScreenPress) => {
            app.screens.pressing(name, GC.screen, given);
          }
        })
      }
    }
  }
}

// A page with its title and the way back.
@ComponentV2
struct Page {
  @Param @Require title: string = '';
  @BuilderParam content: () => void = this.nothing;

  @Builder
  nothing() {
  }

  build() {
    Scroll() {
      Column({ space: 16 }) {
        PageTitle({
          title: this.title, back: () => {
            places.back();
          }
        })
        this.content()
      }
      .padding(24)
      .alignItems(HorizontalAlign.Start)
      .width('100%')
    }
    .align(Alignment.Top)
    .width('100%')
    .height('100%')
  }
}

@Entry
@ComponentV2
struct Main {
  aboutToAppear(): void {
    app.member.context = this.getUIContext().getHostContext() as common.UIAbilityContext;
  }

  // The system's way back: what lies over the app first, then the pages. From
  // the lock it leaves the app.
  onBackPress(): boolean {
    return !entry.locked && coverBack();
  }

  @Builder
  page(name: string, at: At) {
    NavDestination() {
      if (name === Places.DEVICE) {
        DeviceDetail({
          deviceId: at.device, close: () => {
            places.back();
          }
        })
      } else if (name === Places.ARRANGE) {
        ArrangePage({ device: at.device, collection: at.collection })
      } else if (name === Places.COLLECTION) {
        CollectionPage({ collectionId: at.collection })
      } else if (name === Places.NAME) {
        NamePage({ collection: at.collection, device: at.device, now: at.name })
      } else if (name === Places.KEYBOARD) {
        KeyboardPage()
      } else if (name === Places.SETTINGS) {
        Page({ title: t('settings_title') }) {
          SettingsBody()
        }
      } else if (name === Places.PASTE) {
        PastePage({ device: at.device })
      } else if (name === Places.COPIES) {
        CopiesPage()
      } else if (name === Places.WHY) {
        Page({ title: t('why_screen') }) {
          WhySection({
            over: () => {
              places.back();
            }
          })
        }
      }
    }
    .hideTitleBar(true)
    .backgroundColor($r('app.color.background'))
    .onBackPressed(() => coverBack())
  }

  @Builder
  lock() {
    LockView()
  }

  build() {
    Stack() {
      Navigation(places.stack) {
        if (app.flows.home) {
          HomeView()
        } else {
          StartView()
        }
      }
      .mode(NavigationMode.Stack)
      .hideTitleBar(true)
      .hideToolBar(true)
      .navDestination(this.page)
      Covers()
      // Until the lock is there, which lies over the sheets and dialogs too.
      if (entry.locked) {
        Column()
          .width('100%')
          .height('100%')
          .backgroundColor($r('app.color.background'))
      }
    }
    .width('100%')
    .height('100%')
    .backgroundColor($r('app.color.background'))
    .bindContentCover(entry.locked, this.lock(), {
      modalTransition: ModalTransition.NONE, onWillDismiss: () => {
        (this.getUIContext().getHostContext() as common.UIAbilityContext).moveAbilityToBackground().catch((e: Error) => {
          Errors.log(`app: does not go back: ${e.message}`);
        });
      }
    })
  }
}
