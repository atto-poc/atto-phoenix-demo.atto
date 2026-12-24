#!/usr/bin/env python3
"""Checks only newly authored source-level HTTP routing fixtures, not native Atto execution."""
import pathlib
import re

root = pathlib.Path(__file__).resolve().parents[1]
source = (root / "src/http_route_smoke.atto").read_text()
assert source.startswith("use namespace http_smoke;"), "missing namespace"
assert "define actor HttpRouteActor as" in source, "routing must be actor-owned"
assert "receive(ActorMail<List<int>> mail)" in source
assert "self.send(response);" in source
assert "network.listen_async(\"127.0.0.1\", 18787)" in source
assert "spawn HttpRouteActor()" in source
# Imperative early returns must use `do if`; unprefixed `if` is value-producing.
for condition in [
    "prefix_matches(borrow! request, borrow! health)",
    "prefix_matches(borrow! request, borrow! ready)",
    "!prefix_matches(borrow! request, borrow! method)",
]:
    assert f"do if {condition} then" in source, f"imperative do if missing: {condition}"
assert "if !complete then request = []; fi" in source, "incomplete lines must fail closed"
assert "for let attempt = 0; attempt < 16;" in source
assert "socket.read_bytes_async(128)" in source

def byte_literals(s):
    return [bytes(int(x.strip()) for x in raw.split(",")).decode("ascii")
            for raw in re.findall(r"return \[ ([0-9, ]+) \];", s)]

responses = byte_literals(source)
expected = [
    ("200 OK", "text/plain", "ok"),
    ("200 OK", "application/json", '{"status":"ok"}'),
    ("400 Bad Request", "text/plain", "bad request"),
    ("404 Not Found", "text/plain", "not found"),
]
assert len(responses) == 4, f"expected four literal responses, got {len(responses)}"
for response, (status, content_type, body) in zip(responses, expected):
    headers, payload = response.split("\r\n\r\n", 1)
    assert headers.startswith(f"HTTP/1.1 {status}\r\n"), headers
    assert f"Content-Type: {content_type}" in headers
    assert f"Content-Length: {len(body.encode('ascii'))}" in headers
    assert "Connection: close" in headers
    assert payload == body

prefixes = re.findall(r"val List<int> (health|ready|method) = \[ ([0-9, ]+) \];", source)
assert len(prefixes) == 3
decoded = {name: bytes(int(v.strip()) for v in raw.split(",")).decode("ascii")
           for name, raw in prefixes}
assert decoded == {"health":"GET /health HTTP/1.1\r\n",
                   "ready":"GET /json HTTP/1.1\r\n", "method":"GET "}

print("HTTP_ACTOR_SOURCE_CONTRACT=PASS ROUTES=4 NATIVE_ATTO_GUEST=NOT_EXECUTED")
