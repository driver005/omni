#!/usr/bin/env python3
"""Minimal Stripe API stand-in for the payments e2e test."""
import json
import sys
import uuid
from http.server import BaseHTTPRequestHandler, HTTPServer


class Handler(BaseHTTPRequestHandler):
    def _reply(self, payload):
        body = json.dumps(payload).encode()
        self.send_response(200)
        self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_POST(self):
        length = int(self.headers.get("content-length", "0"))
        self.rfile.read(length)
        if not self.headers.get("Authorization", "").startswith("Bearer "):
            self.send_response(401)
            self.end_headers()
            return
        if not self.headers.get("Idempotency-Key"):
            self.send_response(400)
            self.end_headers()
            return
        path = self.path.split("?")[0]
        reference = "pi_mock_" + uuid.uuid4().hex[:12]
        if path == "/v1/payment_intents":
            self._reply({"id": reference, "status": "succeeded", "object": "payment_intent"})
        elif path.endswith("/capture"):
            self._reply({"id": path.split("/")[3], "status": "succeeded", "object": "payment_intent"})
        elif path.endswith("/cancel"):
            self._reply({"id": path.split("/")[3], "status": "canceled", "object": "payment_intent"})
        elif path == "/v1/refunds":
            self._reply({"id": "re_mock_" + uuid.uuid4().hex[:12], "status": "succeeded", "object": "refund"})
        elif path == "/v1/payouts":
            self._reply({"id": "po_mock_" + uuid.uuid4().hex[:12], "status": "paid", "object": "payout"})
        else:
            self.send_response(404)
            self.end_headers()

    def log_message(self, *_args):
        return


if __name__ == "__main__":
    port = int(sys.argv[1]) if len(sys.argv) > 1 else 12111
    HTTPServer(("127.0.0.1", port), Handler).serve_forever()
