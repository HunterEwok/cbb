# protobufjs

The minimal build of protobuf.js, the runtime of the app API's messages (`ets/api/cbb.js`): the
writer, the reader and their helpers, without reflection or code made at run time, which
HarmonyOS does not run.

`minimal.js` is `dist/minimal/protobuf.js` of the npm package `protobufjs`, at the version that
`apps/harmony/api/package.json` names, and `LICENSE` is its license (BSD 3-Clause). Do not edit
them: `apps/harmony/api/gen.sh` writes both, together with the messages.

Changes: a few lines around the bundle make it an ES module, and the line that names
its source map is gone. `minimal.d.ts`, the types of what the app uses, is the project's own.
