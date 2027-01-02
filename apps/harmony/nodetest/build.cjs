// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Turns the app's ArkTS into JavaScript for the tests under Node (run.sh):
//   node build.cjs OUT
// with TypeScript's tsc (node_modules, package-lock.json), without type
// checks, each file with its source map, so that coverage names the .ets
// lines; the API's messages (ets/api/cbb.js, protobuf.js's code) go to
// CommonJS too. tsc reads no .ets file, so the files are copied as .ts into
// OUT/src first. arkui.cjs makes TypeScript of the pages and components; the
// abilities and the widgets are left out.
'use strict';
const fs = require('fs');
const path = require('path');
const { spawnSync } = require('child_process');
const arkui = require('./arkui.cjs');
const out = path.resolve(process.argv[2]);
const app = path.resolve(__dirname, '..');
const src = path.join(out, 'src');
const emit = path.join(out, 'emit');
const skipped = ['widget', 'entryability', 'entrybackupability', 'entryformability', 'wearability'];
// Each copy's original, by its path relative to app with the emitted name.
const origins = new Map();

function walk(dir) {
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    const p = path.join(dir, e.name);
    if (e.isDirectory()) {
      if (!skipped.includes(e.name)) walk(p);
      continue;
    }
    if (!p.endsWith('.ets') && !p.endsWith('.js')) continue;
    const rel = path.relative(app, p);
    const copy = path.join(src, rel.replace(/\.ets$/, '.ts'));
    fs.mkdirSync(path.dirname(copy), { recursive: true });
    const text = p.endsWith('.ets') ? fs.readFileSync(p, 'utf8') : '';
    if (/\bstruct \w+ \{/.test(text)) {
      fs.writeFileSync(copy, arkui.turned(text, rel));
    } else {
      fs.copyFileSync(p, copy);
    }
    origins.set(rel.replace(/\.ets$/, '.js'), p);
  }
}

fs.rmSync(src, { recursive: true, force: true });
fs.rmSync(emit, { recursive: true, force: true });
walk(path.join(app, 'entry/src/main/ets'));
walk(path.join(app, 'wearable/src/main/ets'));
walk(path.join(app, 'entry/src/ohosTest/ets'));

// Emit only: one output per input, no type checks; protobuf.js's own code
// (allowJs) is not the app's, so only its syntax counts.
fs.writeFileSync(path.join(src, 'tsconfig.json'), JSON.stringify({
  compilerOptions: {
    target: 'ES2022', module: 'commonjs', experimentalDecorators: true, sourceMap: true,
    noCheck: true, isolatedModules: true, allowJs: true, noEmitOnError: true,
    rootDir: '.', outDir: emit, types: [],
  },
  include: ['**/*.ts', '**/*.js'],
}, null, 2));
// Run from the copies, so that the diagnostics name their paths from app.
// node_modules/.bin/tsc may be ohos-typescript's, of an older language.
const tsc = spawnSync(path.join(__dirname, 'node_modules/typescript/bin/tsc'), ['-p', 'tsconfig.json', '--pretty', 'false'],
  { cwd: src, encoding: 'utf8' });
const said = `${tsc.stdout || ''}${tsc.stderr || ''}`.trim();
if (tsc.error || tsc.status !== 0 || said.length > 0) {
  // As the app's .ets files, which the copies stand for.
  console.error(said.replace(/^([^\s(]+)\.ts\(/gm, (m, f) => (origins.get(`${f}.js`) || '').endsWith('.ets') ? `${f}.ets(` : m) ||
    String(tsc.error || `tsc exited with ${tsc.status}`));
  process.exit(1);
}

for (const [rel, origin] of origins) {
  const js = path.join(emit, rel);
  const dst = path.join(out, rel);
  fs.mkdirSync(path.dirname(dst), { recursive: true });
  const code = fs.readFileSync(js, 'utf8').replace(/\/\/# sourceMappingURL=.*$/m, '');
  if (origin.endsWith('.js')) {
    fs.writeFileSync(dst, code);
    continue;
  }
  const map = JSON.parse(fs.readFileSync(`${js}.map`, 'utf8'));
  map.sources = [origin];
  delete map.sourceRoot;
  fs.writeFileSync(dst, code + '//# sourceMappingURL=data:application/json;base64,' +
    Buffer.from(JSON.stringify(map)).toString('base64') + '\n');
}
fs.rmSync(src, { recursive: true, force: true });
fs.rmSync(emit, { recursive: true, force: true });
