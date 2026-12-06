<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Bug reports and the collector

For maintainers. Bug reports and the collector.

## Bug reports

The apps and `cbb` seal each bug report to the robot's key, an X-Wing key pair the maintainer
made with `cbb-bug keygen` ([Bug reports](../core-api.md#bug-reports)). Its public half is
`ROBOT_KEY_B64` in `core/src/bug.rs`; with it empty, nothing is sent, and a test of the core
fails. The secret was made on the maintainer's Mac, at `~/.config/cbb-release/bug/robot.secret`
(mode `0600`), with a copy in the encrypted backup of the release keys. A copy lies on
`cbb.tools` too, encrypted by `systemd-creds` for the collector alone ([The
collector](#the-collector)), which opens the reports there: they hold templates of the code
and no values put into them, so the secret on the server opens nothing personal. Without it no
report opens, ever.

On `cbb.tools`, nginx serves `bug.cbb.tools` (`packaging/linux/nginx-bug.conf`, installed as
`/etc/nginx/conf.d/bug.cbb.tools.conf`) and passes the posts to `cbb-bug`
(`packaging/linux/cbb-bug.service`, from the Linux release archive), which keeps the sealed
reports by day for 30 days and gives them, still sealed, to the collector on a second loopback
port (`-feed 127.0.0.1:8792`). `bug.cbb.tools` has the server's IPv4 address and an IPv6 address of
its own (`…:2cbb`, like `mail.cbb.tools`' `…:1cbb`, which the server never sends from). Its DNS
records stay unproxied (DNS only): nginx limits each client address, which a proxy would hide.
nginx's ACME module gets the certificate from the `letsencrypt` issuer that `cbb.tools.conf`
declares, as for `dl.cbb.tools`, so no certbot runs.

To set the receiver up, from a release whose Linux archive carries `cbb-bug`:

```sh
sudo install -m 755 -o root -g root cbb-bug /usr/local/bin/cbb-bug
sudo install -m 644 -o root -g root cbb-bug.service /etc/systemd/system/cbb-bug.service
sudo systemctl daemon-reload && sudo systemctl enable --now cbb-bug
curl -s -o /dev/null -w '%{http_code}\n' http://127.0.0.1:8791/        # 405
sudo install -m 644 -o root -g root nginx-bug.conf /etc/nginx/conf.d/bug.cbb.tools.conf
sudo nginx -t && sudo systemctl reload nginx
curl -s -o /dev/null -w '%{http_code}\n' https://bug.cbb.tools/          # 403, from anywhere
curl -s -o /dev/null -w '%{http_code}\n' -X POST -d x https://bug.cbb.tools/   # 400
```

A later release replaces the binary with the same `install` line and `sudo systemctl restart
cbb-bug`. The reports lie in `/var/lib/private/cbb-bug` (`DynamicUser`, readable by root only).
The collector opens them by itself; to read them by hand, copy the folder to the Mac and open
it there:

```sh
ssh cbb.tools 'sudo tar -C /var/lib/private -czf - cbb-bug' > ~/cbb-bugs.tgz
mkdir -p ~/cbb-bugs && tar -xzf ~/cbb-bugs.tgz -C ~/cbb-bugs
cbb-bug read ~/.config/cbb-release/bug/robot.secret ~/cbb-bugs
```

To replace the key, make a new pair, put its public half in `ROBOT_KEY_B64`, and keep the old
secret until the last release that sealed to it is 30 days old.

## The collector

`cbb-digest` on `cbb.tools` (`packaging/linux/cbb-digest.service`, from the Linux release
archive) gathers what goes wrong and mails it to the maintainer. Every ten minutes it asks its
sources what is new and keeps it as records of one shape for 90 days in
`/var/lib/private/cbb-digest`:

- **GitHub**: the finished runs of the scheduled workflows (`-github-workflows a.yml,b.yml`
  names others), with a red run's failing jobs and steps, asked with a fine-grained token that
  may only read Actions.
- **Machines**: the runs that the maintainer's computers send after their own test runs, with
  `CBB_DIGEST_TOKEN=... cbb-digest send -url https://digest.cbb.tools/v1/runs -job tests -failed
  -log run.log` (`-ok` for a green one; `-log -` reads the log on input, of which the last 8 KiB
  go). Each machine has a token of its own, made on `cbb.tools` with `sudo cbb-digest machine
  NAME`, which prints it once; the collector keeps only its SHA-256 in
  `/etc/cbb/digest/machines.json`. nginx serves `digest.cbb.tools`
  (`packaging/linux/nginx-digest.conf`) and passes the posts to its loopback port 8793.
- **Crash reports**: `cbb-bug`'s sealed reports from its feed, which it opens with the robot's
  secret.
- **Mails** to `*@cbb.tools` from the `cbb_mail` database (`incoming_emails`), read by `psql`
  as the role `cbb_digest`, which may read only the columns the query takes (the default in
  `member/src/digestd/sources.rs`; `-mail-query FILE` gives another, whose columns are `id`,
  `at` in ms, `sender`, `recipient`, `subject`, `body`, and optionally `spam` and `action`).
  A mail that needs an answer (`ai_action_needed`) comes first in the summary; one whose
  `spam_score` is above `-mail-spam-above SCORE` is only counted. Only the sender's domain is
  kept, never the whole address.

It mails at once a red run of any source, a crash fingerprint that reached ten reports in a day,
and a source that failed six rounds in a row; on Monday at 07:00 UTC (`-weekly-hour`) it mails
the week: a table the code builds, under a summary an AI service writes from it. The service is
asked without tools, at a chat completions endpoint (`-ai-url`, `-ai-model`), and only one that
does not train on what it is sent is used; everything it gets is marked as data, so a crafted
mail or log can spoil only the summary. When it does not answer, the table goes alone. Mails
are in Russian (`CBB_LANG=ru` in the unit; `en` for English). Debug mode (`-debug` or `CBB_DEBUG=1`) puts
a failure's real error in the mail; release mode only says that it failed, and the service's
log has the error in both. The weekly summaries are kept in `summaries/`.

Mail goes out through the Cloudflare Worker in `packaging/cloudflare/digest-mail`, since
`cbb.tools` sends no mail itself: the Worker takes the collector's posts with its token and
sends them from `digest@cbb.tools` to the one address its `send_email` binding allows.

Its secrets are encrypted by `systemd-creds` in `/etc/cbb/digest/` (`robot.cred`,
`github.cred`, `ai.cred`, `mail.cred`, and `pgpass.cred`, the database role's password as a
`pgpass` line); a secret left empty turns its part off. The other
settings go in `/etc/cbb/digest.env` as `CBB_DIGEST_FLAGS`. To set it up, from a release whose
Linux archive carries `cbb-digest`:

```sh
sudo install -m 755 -o root -g root cbb-digest /usr/local/bin/cbb-digest
sudo install -d -m 700 /etc/cbb/digest
# The mail database's role, which reads only the columns the collector takes.
pw=$(openssl rand -hex 24)
sudo -u postgres psql -d cbb_mail -v pw="$pw" <<'SQL'
CREATE ROLE cbb_digest LOGIN PASSWORD :'pw';
GRANT CONNECT ON DATABASE cbb_mail TO cbb_digest;
GRANT USAGE ON SCHEMA public TO cbb_digest;
GRANT SELECT (id, sender_email, recipient_email, subject, body_text, received_at, spam_score, ai_action_needed) ON incoming_emails TO cbb_digest;
SQL
printf '127.0.0.1:5432:cbb_mail:cbb_digest:%s\n' "$pw" | sudo systemd-creds encrypt --name=pgpass - /etc/cbb/digest/pgpass.cred
unset pw
# Each secret from a file of its own, then the file goes.
sudo systemd-creds encrypt --name=robot.secret robot.secret /etc/cbb/digest/robot.cred
sudo systemd-creds encrypt --name=github.token github.token /etc/cbb/digest/github.cred
sudo systemd-creds encrypt --name=ai.key ai.key /etc/cbb/digest/ai.cred
sudo systemd-creds encrypt --name=mail.token mail.token /etc/cbb/digest/mail.cred
echo 'CBB_DIGEST_FLAGS="-ai-url URL -ai-model MODEL -mail-url WORKER_URL -mail-db postgresql://cbb_digest@127.0.0.1/cbb_mail"' | sudo tee /etc/cbb/digest.env
sudo install -m 644 -o root -g root cbb-digest.service /etc/systemd/system/cbb-digest.service
sudo systemctl daemon-reload && sudo systemctl enable --now cbb-digest
sudo install -m 644 -o root -g root nginx-digest.conf /etc/nginx/conf.d/digest.cbb.tools.conf
sudo nginx -t && sudo systemctl reload nginx
sudo cbb-digest machine laptop        # the laptop's token, once
```

`cbb-digest -weekly-now` with the same flags sends the week's mail at once, to try the setup.
