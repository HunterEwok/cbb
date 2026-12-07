// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The collector's mail Worker (docs/maintainers/bugs-and-collector.md, "The
// collector"): cbb-digest posts {"subject", "text"} with its token, and the
// Worker sends it from digest@cbb.tools to the one address its send_email
// binding allows (wrangler.toml). Anything else is refused.

const FROM = "digest@cbb.tools";
const MAX_SUBJECT = 200;
const MAX_TEXT = 512 * 1024;

// Whether a and b are the same, comparing every byte.
function same(a, b) {
  const x = new TextEncoder().encode(a);
  const y = new TextEncoder().encode(b);
  let diff = x.length ^ y.length;
  for (let i = 0; i < Math.max(x.length, y.length); i++) {
    diff |= (x[i] ?? 0) ^ (y[i] ?? 0);
  }
  return diff === 0;
}

function answer(status, error) {
  return Response.json(error ? { error } : { sent: true }, { status });
}

export default {
  async fetch(request, env) {
    if (request.method !== "POST" || new URL(request.url).pathname !== "/") {
      return answer(404, "post a mail to /");
    }
    const auth = request.headers.get("Authorization") ?? "";
    if (!env.TOKEN || !same(auth, `Bearer ${env.TOKEN}`)) {
      return answer(401, "this token is not the collector's");
    }
    let mail;
    try {
      mail = await request.json();
    } catch {
      return answer(400, "this is not a mail");
    }
    const subject = String(mail?.subject ?? "").replace(/[\r\n]+/g, " ").slice(0, MAX_SUBJECT);
    const text = String(mail?.text ?? "").slice(0, MAX_TEXT);
    if (!subject || !text) {
      return answer(400, "a mail needs a subject and a text");
    }
    try {
      await env.MAIL.send({ from: FROM, to: env.TO, subject, text });
    } catch (e) {
      return answer(502, `${e?.code ?? "send"}: ${e?.message ?? e}`);
    }
    return answer(200);
  },
};
