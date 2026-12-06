# Google

Vale's style for the
[Google developer documentation style guide](https://developers.google.com/style),
copied from [`vale-cli/Google`](https://github.com/vale-cli/Google) release v0.7.2
(`Google.zip`, SHA-256
`c1f61ae1c4cee3f2c2ffb2912fbbdff48a02c0e47e114dfd6435b15438171d97`). The project is a
community port: Google neither maintains nor endorses it.

No changes: the levels that the documentation check sets differently, and the rules it turns
off, are in [`../../vale.ini`](../../vale.ini), and the project's words that the word list
would change are in [`../../styles/config/vocabularies/Cbb`](../../styles/config/vocabularies/Cbb/accept.txt).

The rules are under the MIT license in [LICENSE](LICENSE), not under the AGPL.

To update it, unpack `Google.zip` of a newer release over this folder, keep this README,
record the version and checksum here, and run `go run ./tools/docs`.
