# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok
"""A stand-in for RuStore's publishing API, for packaging/rustore/test.sh.

    python3 fake.py PORT PUBLIC_KEY_PEM LOG

It answers the four calls upload.sh makes as RuStore's pages describe them,
checks the token's signature with the public key (through openssl, as
upload.sh signs with it), refuses a call without the token it gave, and writes
each call it took to LOG, one line each: the call, then what it checked.
"""
import base64
import email.parser
import email.policy
import json
import os
import re
import subprocess
import sys
import tempfile
from http.server import BaseHTTPRequestHandler, HTTPServer

PORT, PUBLIC, LOG = int(sys.argv[1]), sys.argv[2], sys.argv[3]
TOKEN = "fake-jwe"
VERSION = 4242


def log(line):
    with open(LOG, "a") as f:
        f.write(line + "\n")


def verified(message, signature):
    with tempfile.NamedTemporaryFile(delete=False) as sig:
        sig.write(base64.b64decode(signature))
    try:
        r = subprocess.run(
            ["openssl", "dgst", "-sha512", "-verify", PUBLIC, "-signature", sig.name],
            input=message.encode(), capture_output=True,
        )
        return r.returncode == 0
    finally:
        os.unlink(sig.name)


class Handler(BaseHTTPRequestHandler):
    def answer(self, status, body):
        data = json.dumps(body).encode()
        self.send_response(status)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def refuse(self, status, message):
        log("refused " + self.path + ": " + message)
        self.answer(status, {"code": "error", "message": message, "timestamp": "now"})

    def do_POST(self):
        body = self.rfile.read(int(self.headers.get("Content-Length", 0)))
        if self.path == "/public/auth":
            req = json.loads(body)
            if not verified(req["keyId"] + req["timestamp"], req["signature"]):
                return self.refuse(400, "Signature encode error")
            log("auth " + req["keyId"])
            return self.answer(200, {"code": "OK", "body": {"jwe": TOKEN, "ttl": 900}, "timestamp": "now"})
        if self.headers.get("Public-Token") != TOKEN:
            return self.refuse(401, "no token")
        m = re.fullmatch(r"/public/v1/application/([\w.]+)/version(?:/(\d+)/(aab|commit))?", self.path)
        if not m:
            return self.refuse(404, "no such call")
        package, version, what = m.groups()
        if what is None:
            req = json.loads(body)
            log(f"draft {package} {req['publishType']} {json.dumps(req['whatsNew'], ensure_ascii=False)}")
            return self.answer(200, {"code": "OK", "body": VERSION, "timestamp": "now"})
        if int(version) != VERSION:
            return self.refuse(404, "no such version")
        if what == "aab":
            head = b"Content-Type: " + self.headers["Content-Type"].encode() + b"\r\n\r\n"
            parts = email.parser.BytesParser(policy=email.policy.HTTP).parsebytes(head + body)
            files = [p for p in parts.iter_parts() if p.get_param("name", header="content-disposition") == "file"]
            if len(files) != 1:
                return self.refuse(400, "no file")
            log(f"aab {package} {version} {files[0].get_filename()} {len(files[0].get_payload(decode=True))}")
            return self.answer(200, {"code": "OK", "message": "Successful result", "body": {}, "timestamp": "now"})
        log(f"commit {package} {version}")
        return self.answer(200, {"code": "OK", "timestamp": "now"})

    def log_message(self, *args):
        pass


HTTPServer(("127.0.0.1", PORT), Handler).serve_forever()
