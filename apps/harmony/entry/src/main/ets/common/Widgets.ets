// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// What the home-screen widget "Sync clipboard" shows (Form Kit,
// entryformability/EntryFormAbility.ets, widget/pages/SyncCard.ets): whether
// the phone has a group, whether sync is on and how many devices are online,
// kept in the preferences "widget" with the widgets' IDs. The app writes the
// state and pushes it to each widget; the form ability, in a process of its
// own, adds and removes the IDs and gives a new widget the state. The store
// also keeps a random token that only the app's own widgets carry, so that
// the app takes a widget's tap to turn sync off (sync_toggle) from them
// alone: the app's ability is exported, and any app can open it.

import { common } from '@kit.AbilityKit';
import { preferences } from '@kit.ArkData';
import { cryptoFramework } from '@kit.CryptoArchitectureKit';
import { formBindingData, formProvider } from '@kit.FormKit';
import { Errors } from '../core/Errors';

const STORE: string = 'widget';

export interface WidgetState {
  group: boolean;
  syncOn: boolean;
  online: number;
}

// The store as on disk: the other process may have changed it.
function store(context: common.Context): preferences.Preferences {
  preferences.removePreferencesFromCacheSync(context, { name: STORE });
  return preferences.getPreferencesSync(context, { name: STORE });
}

export function widgetIds(context: common.Context): string[] {
  return store(context).getSync('ids', []) as string[];
}

export function addWidget(context: common.Context, id: string): void {
  const s = store(context);
  const ids = s.getSync('ids', []) as string[];
  if (!ids.includes(id)) {
    ids.push(id);
    s.putSync('ids', ids);
    s.flushSync();
  }
}

export function removeWidget(context: common.Context, id: string): void {
  const s = store(context);
  const ids = (s.getSync('ids', []) as string[]).filter((x: string) => x !== id);
  s.putSync('ids', ids);
  s.flushSync();
}

// The widgets' token, made once: 16 random bytes in hex.
function token(s: preferences.Preferences): string {
  const kept = s.getSync('token', '') as string;
  if (kept.length > 0) {
    return kept;
  }
  const bytes = cryptoFramework.createRandom().generateRandomSync(16).data;
  const made = Array.from(bytes).map((b: number) => b.toString(16).padStart(2, '0')).join('');
  s.putSync('token', made);
  s.flushSync();
  return made;
}

// Whether given is the token the app's own widgets carry.
export function fromWidget(context: common.Context, given: string): boolean {
  return sameToken(store(context).getSync('token', '') as string, given);
}

// Whether a tap's token given is the widgets' token kept; none kept, none
// matches.
export function sameToken(kept: string, given: string): boolean {
  return kept.length > 0 && given === kept;
}

// The state as the widget's data, with the token its taps carry.
export function widgetData(context: common.Context): formBindingData.FormBindingData {
  const s = store(context);
  const data: Record<string, Object> = {
    'group': s.getSync('group', false) as boolean,
    'syncOn': s.getSync('syncOn', true) as boolean,
    'online': s.getSync('online', 0) as number,
    'token': token(s)
  };
  return formBindingData.createFormBindingData(data);
}

// Keeps the state and shows it on every widget.
export function showOnWidgets(context: common.Context, state: WidgetState): void {
  const s = store(context);
  s.putSync('group', state.group);
  s.putSync('syncOn', state.syncOn);
  s.putSync('online', state.online);
  s.flushSync();
  const data = widgetData(context);
  for (const id of s.getSync('ids', []) as string[]) {
    formProvider.updateForm(id, data).catch((e: Error) => {
      Errors.log(`widget: ${id} not updated: ${e.message}`);
    });
  }
}
