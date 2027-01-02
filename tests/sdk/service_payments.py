# SPDX-License-Identifier: GPL-3.0-only
"""Test hosted payments with independent signatures and an offline HTTP peer."""
import base64
import hmac
import http.server
import json
from pathlib import Path
import secrets
import subprocess
import threading
import time
import urllib.parse


ROOT = Path(__file__).resolve().parents[2]
PROGRAMS = ROOT / "tests/programs/service_clients"


def notifications(sdk, folder):
    client = folder / "notifications"
    subprocess.run([sdk / "rustv1", "build", "--sdk-only", PROGRAMS / "payments.rv", "-o", client],
                   check=True)
    key = secrets.token_hex(32)
    body = '{ "name": "A + 茶", "id": "event" }'
    now = int(time.time())

    def sign(value):
        return hmac.digest(key.encode(), value.encode(), "sha256").hex()

    def header(timestamp):
        return f"t={timestamp},v1={sign(str(timestamp) + '.' + body)}"

    gift = json.dumps(dict(message_id="message-1", type="Donation", verification_token=key))
    cases = [
        ("stripe", body, header(now), True),
        ("stripe", body, "v1=bad, v0=other, " + header(now), True),
        ("stripe", body, header(now - 900), False),
        ("stripe", body, header(now + 900), False),
        ("stripe", body, header(2**64 - 1), False),
        ("stripe", body, header(now) + f",t={now}", False),
        ("stripe", body, header(now).replace("v1=", "v0="), False),
        ("stripe", body, header(now)[:-1], False),
        ("stripe", body, "t=,v1=abc", False),
        ("stripe", body + " ", header(now), False),
        ("strike", body, sign(body), True),
        ("strike", body + " ", sign(body), False),
        ("strike", body, "z" * 64, False),
        ("kofi", gift, "", True),
        ("kofi", gift.replace("Donation", "Shop Order"), "", False),
        ("kofi", gift.replace(key, secrets.token_hex(32)), "", False),
        ("kofi", '{"type":"Shop Order",' + gift[1:], "", False),
        ("kofi", '{"verification_token":"other",' + gift[1:], "", False),
    ]
    lines = [key]
    for provider, payload, signature, _ in cases:
        lines.extend([provider, payload, signature])
    process = subprocess.run([client], input="\n".join(lines) + "\n", text=True, stdout=subprocess.PIPE,
                             check=True, timeout=60)
    assert process.stdout.splitlines() == ["+" if good else "-" for *_, good in cases]


class Peer(http.server.BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def do_GET(self):
        raw = self.rfile.read(int(self.headers.get("Content-Length", 0)))
        self.server.calls.append((self.command, self.path, self.headers, raw))
        key = self.headers.get("Idempotency-Key")
        code = {"reject": 402, "redirect": 307}.get(key, 200)
        if self.path.endswith("/oauth2/token"):
            body = b'{"access_token":"sandbox-token"}'
        elif code != 200:
            body = b'{"error":"private"}'
        else:
            body = {"array": b"[]", "invalid": b"{", "oversized": b'{"data":"' + b"x" * 262144 + b'"}'}.get(
                key, b'{"fixture":true}')
        self.send_response(code)
        if code == 307:
            self.send_header("Location", "/unexpected")
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        try:
            self.wfile.write(body)
        except (BrokenPipeError, ConnectionResetError):
            if key != "oversized":
                raise

    do_POST = do_GET


def wire(sdk, folder):
    # Replace just the four known authorities before compiling this fixture.
    # The production library has no option to route credentials to a test URL.
    source = (ROOT / "stdlib/service_clients/payments/lib.rv").read_text()
    hosts = {"api.stripe.com": "stripe", "api.strike.me": "strike",
             "api-m.paypal.com": "live", "api-m.sandbox.paypal.com": "sandbox"}
    with http.server.HTTPServer(("127.0.0.1", 0), Peer) as server:
        server.calls = []
        for host, prefix in hosts.items():
            assert "https://" + host in source
            source = source.replace("https://" + host, f"http://127.0.0.1:{server.server_port}/{prefix}")
        remaining = source.replace('"https://"', '').replace('"https://ko-fi.com/"', '')
        assert "http.request(" in source and "https://" not in remaining
        private = folder / "wire.rv"
        private.write_text(source + "\n" + (PROGRAMS / "payment_peer.rv").read_text())
        client = folder / "wire"
        subprocess.run([sdk / "rustv1", "build", "--sdk-only", private, "-o", client], check=True)
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        try:
            subprocess.run([client], check=True, timeout=60)
        finally:
            server.shutdown()
            thread.join()
    reference = "36cc1aae-f045-453a-9c37-048590c926f7"
    item = "A & B + 茶"
    back = "https://shop.example.test/success?language=sv&region=eu"
    cancel = "https://shop.example.test/cancel"
    calls = server.calls
    assert [(method, path) for method, path, _, _ in calls] == [
        ("POST", "/stripe/v1/checkout/sessions"),
        ("POST", "/sandbox/v1/oauth2/token"),
        ("POST", "/sandbox/v2/checkout/orders"),
        ("POST", "/sandbox/v2/checkout/orders/ORDER01/capture"),
        ("POST", "/strike/v1/invoices"),
        ("POST", f"/strike/v1/invoices/{reference}/quote"),
        ("GET", f"/strike/v1/invoices/{reference}"),
        ("GET", "/stripe/v1/checkout/sessions/cs_test_example"),
        ("GET", "/sandbox/v2/checkout/orders/ORDER01"),
        ("GET", "/live/v2/checkout/orders/ORDER02"),
    ] + [("POST", "/stripe/v1/checkout/sessions")] * 5
    auth = "Basic " + base64.b64encode(b"test:example").decode()
    expected = {1: auth, 2: "Bearer sandbox-token", 3: "Bearer sandbox-token",
                8: "Bearer sandbox-token", 9: "Bearer live-example"}
    for i, (method, _, headers, body) in enumerate(calls):
        if method == "GET":
            assert not body and "Idempotency-Key" not in headers and "PayPal-Request-Id" not in headers
        assert headers.get_all("Authorization") == [expected.get(i, "Bearer example")]
        assert headers["Accept"] == "application/json"
    assert calls[0][2]["Idempotency-Key"] == reference
    assert calls[0][2].get_content_type() == "application/x-www-form-urlencoded"
    assert urllib.parse.parse_qs(calls[0][3].decode()) == {
        "mode": ["payment"], "client_reference_id": [reference],
        "success_url": [back], "cancel_url": [cancel], "line_items[0][quantity]": ["1"],
        "line_items[0][price_data][currency]": ["usd"],
        "line_items[0][price_data][unit_amount]": ["1234"],
        "line_items[0][price_data][product_data][name]": [item],
    }
    assert calls[1][3] == b"grant_type=client_credentials"
    assert calls[2][2]["PayPal-Request-Id"] == reference
    assert calls[3][2]["PayPal-Request-Id"] == "second-id"
    for i in (2, 3, 4):
        assert calls[i][2].get_content_type() == "application/json"
    assert json.loads(calls[2][3]) == {
        "intent": "CAPTURE",
        "purchase_units": [{"reference_id": reference, "description": item,
                            "amount": {"currency_code": "GBP", "value": "1.03"}}],
        "payment_source": {"paypal": {"experience_context": {
            "return_url": back, "cancel_url": cancel, "user_action": "PAY_NOW"}}},
    }
    assert json.loads(calls[3][3]) == {}
    assert json.loads(calls[4][3]) == {
        "correlationId": reference, "description": item,
        "amount": {"currency": "USD", "amount": "12.00"},
    }
    assert not calls[5][3]


def check(sdk, folder):
    notifications(sdk, folder)
    wire(sdk, folder)
    print("Payment clients passed with synthetic notifications and a loopback peer")
