// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Reads the examples of the shared screens (screens/examples, docs/screens.md):
// Protobuf's JSON, by the API's own .proto files, into the messages that the
// app's code reads.
'use strict';
const fs = require('node:fs');
const path = require('node:path');
const protobuf = require('protobufjs');

const top = path.resolve(__dirname, '../../..');
const root = new protobuf.Root();
root.resolvePath = (_, target) => (target.startsWith('google/') ? require.resolve(`protobufjs/${target}`) : path.join(top, 'api/proto', target.replace(/^.*api\/proto\//, '')));
root.loadSync('cbb/api/v1/screen.proto');
const ofJson = (name) => {
  const type = root.lookupType(`cbb.api.v1.${name}`);
  return (json) => type.encode(type.fromObject(json)).finish();
};
const screenOf = ofJson('Screen');
const inputOf = ofJson('ScreenInput');

// Each screen of a file once, in the file's order, without its number, with
// the recovery key that it shows, if any. V1 is the app's cbb.api.v1.
function examples(file, V1) {
  const all = JSON.parse(fs.readFileSync(path.join(top, 'screens/examples', `${file}.json`), 'utf8'));
  const shown = new Map();
  const keyOf = (screen) => [screen.move?.key, screen.create?.key].find((k) => k?.text?.length > 0);
  for (const example of all.examples) {
    // A beginning may bring the key, and has inputs only.
    let key = (all.begins?.[example.begin] ?? []).map((i) => V1.ScreenInput.decode(inputOf(i)).answer?.processState?.showRecovery)
      .find((k) => k?.text?.length > 0);
    for (const step of example.steps) {
      if (!step.screen) continue;
      const screen = V1.Screen.decode(screenOf({ ...step.screen, version: 0 }));
      key = keyOf(screen) ?? key;
      const keeps = screen.move?.step === V1.MoveScreen.Step.NEW_KEY || screen.create?.step === V1.CreateScreen.Step.KEY;
      const which = JSON.stringify(screen);
      if (!shown.has(which)) shown.set(which, { screen, key: keeps ? key : undefined });
    }
  }
  return [...shown.values()];
}

module.exports = { examples };
