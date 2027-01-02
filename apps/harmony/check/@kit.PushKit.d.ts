// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok
// What the app uses of the HarmonyOS SDK's Push Kit, which OpenHarmony's SDK
// lacks: declarations for check.sh only, never built into the app.
declare namespace pushService {
  function getToken(): Promise<string>;
  function deleteToken(): Promise<void>;
}
export { pushService };
