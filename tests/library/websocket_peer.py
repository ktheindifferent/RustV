# SPDX-License-Identifier: GPL-3.0-only
"""Independent loopback peer for both directions of the RustV WebSocket API."""
import base64
import contextlib
import hashlib
import socket
import subprocess

KEY = b"dGhlIHNhbXBsZSBub25jZQ=="
ACCEPT = b"s3pPLMBiTxaQ9kYGzzhZRbK+xOo="
REQUEST = (b"GET /chat HTTP/1.1\r\nHost: localhost\r\nConnection: keep-alive, Upgrade\r\n"
           b"uPgRaDe:\tWebSocket\r\nSec-WebSocket-Version: 13\r\nSec-WebSocket-Key: " + KEY + b"\r\n\r\n")
RESPONSE = (b"HTTP/1.1 101 Switching Protocols\r\nConnection: UpGrade\r\n"
            b"Upgrade: WebSocket\r\nSec-WebSocket-Accept: ")


def frame(op, data, masked, last=True):
    n = len(data)
    header = bytes([op | (128 if last else 0)])
    flag = 128 if masked else 0
    if n <= 125:
        header += bytes([flag | n])
    elif n <= 65535:
        header += bytes([flag | 126]) + n.to_bytes(2, "big")
    else:
        header += bytes([flag | 127]) + n.to_bytes(8, "big")
    if not masked:
        return header + data
    # A fixed, reproducible mask in the test fixture only.
    mask = bytes.fromhex("37fa213d")
    return header + mask + xor(data, mask)


def xor(data, mask):
    result = bytearray(data)
    for i, key in enumerate(mask):
        result[i::4] = data[i::4].translate(bytes(c ^ key for c in range(256)))
    return bytes(result)


def take(stream, n):
    data = stream.read(n)
    assert len(data) == n, (n, len(data))
    return data


def expect(stream, op, payload, masked):
    first, second = take(stream, 2)
    assert first == 128 | op and bool(second & 128) == masked, (first, second, op)
    n = second & 127
    if n in (126, 127):
        width = 2 if n == 126 else 8
        n = int.from_bytes(take(stream, width), "big")
        assert (width == 2 and 125 < n < 65536) or (width == 8 and n >= 65536)
    assert n == len(payload), (n, len(payload))
    key = take(stream, 4) if masked else None
    raw = take(stream, n)
    assert (xor(raw, key) if masked else raw) == payload


@contextlib.contextmanager
def peer(app, rust_server, mode):
    with contextlib.ExitStack() as stack:
        address = "server"
        if not rust_server:
            listener = stack.enter_context(socket.create_server(("127.0.0.1", 0)))
            listener.settimeout(10)
            address = f"ws://127.0.0.1:{listener.getsockname()[1]}/chat?q=%20"
        process = subprocess.Popen([app, address, mode], stdout=subprocess.PIPE, text=True)
        try:
            if rust_server:
                line = process.stdout.readline().strip()
                assert line.startswith("127.0.0.1:"), line
                connection = socket.create_connection(("127.0.0.1", int(line.split(":")[1])), timeout=10)
            else:
                connection, _ = listener.accept()
            stack.enter_context(connection)
            connection.settimeout(10)
            stream = stack.enter_context(connection.makefile("rb"))
            if not rust_server:
                assert stream.readline() == b"GET /chat?q=%20 HTTP/1.1\r\n"
                fields = headers(stream)
                assert fields[b"host"] == address.split("/")[2].encode()
                assert fields[b"upgrade"].lower() == b"websocket"
                assert fields[b"connection"].lower() == b"upgrade"
                assert fields[b"sec-websocket-version"] == b"13"
                key = fields[b"sec-websocket-key"]
                assert len(base64.b64decode(key, validate=True)) == 16
                digest = hashlib.sha1(key + b"258EAFA5-E914-47DA-95CA-C5AB0DC85B11").digest()
                upgrade = RESPONSE + base64.b64encode(digest) + b"\r\n\r\n"
            else:
                upgrade = REQUEST
            yield connection, stream, upgrade
            output, _ = process.communicate(timeout=15)
            assert process.returncode == 0
            assert output == ("rejected\n" if mode in ("reject", "invalid") else "done\n"), output
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()
            process.stdout.close()


def headers(stream):
    fields = {}
    while True:
        line = stream.readline()
        if line == b"\r\n":
            return fields
        name, value = line.split(b":", 1)
        assert name.lower() not in fields
        fields[name.lower()] = value.strip()


def accepted(stream):
    assert stream.readline().startswith(b"HTTP/1.1 101 ")
    assert headers(stream)[b"sec-websocket-accept"] == ACCEPT


def exchange(app, server):
    with peer(app, server, "frames" if server else "resume") as (conn, stream, upgrade):
        def outgoing(op, data, last=True):
            return frame(op, data, server, last)

        first = outgoing(1, b"a\xf0\x9f", False)
        end = outgoing(0, b"\x8c\xb1b")
        ping = outgoing(9, b"tick")
        if server:
            conn.sendall(upgrade[:7])
            conn.sendall(upgrade[7:])
            accepted(stream)
            conn.sendall(first + ping + outgoing(10, b"other") + end)
        else:
            # The response, its first fragment and a partial continuation
            # arrive together. Finish the frame after a receive timeout.
            conn.sendall(upgrade + first + ping + end[:3])
        expect(stream, 10, b"tick", not server)
        if not server:
            expect(stream, 1, b"resume", True)
            conn.sendall(end[3:])
        expect(stream, 1, "a🌱b".encode(), not server)
        for size in (0, 125, 126, 65535, 65536, 4194304):
            value = (bytes(range(256)) * (1 + size // 256))[:size]
            conn.sendall(outgoing(2, value))
            expect(stream, 2, value, not server)
        # The close frame interrupts an unfinished data message. It has
        # its own body and is echoed without the earlier fragment.
        conn.sendall(outgoing(2, b"partial", False) + outgoing(9, b"") + outgoing(8, b"\x03\xe8done"))
        expect(stream, 10, b"", not server)
        expect(stream, 8, b"\x03\xe8done", not server)


def check_upgrades(app):
    for request in [
        REQUEST.replace(b"GET", b"POST"),
        REQUEST.replace(b"keep-alive, Upgrade", b"keep-alive"),
        REQUEST.replace(KEY, b"not-a-key"),
        REQUEST.replace(KEY, KEY + b"\r\nSec-WebSocket-Key: " + KEY),
        REQUEST.replace(b"Version: 13", b"Version: 12"),
        REQUEST.replace(b"Host:", b"Host :"),
    ]:
        with peer(app, True, "reject") as (conn, stream, _):
            conn.sendall(request)
            status = b"426" if b"Version: 12" in request else b"400"
            assert stream.readline().split()[1] == status
    for extra in [b"", b"Sec-WebSocket-Protocol: unexpected", b"Sec-WebSocket-Extensions: permessage-deflate"]:
        with peer(app, False, "reject") as (conn, stream, reply):
            if extra:
                conn.sendall(reply[:-2] + extra + b"\r\n\r\n")
            else:
                conn.sendall(RESPONSE + b"wrong\r\n\r\n")


def check_protocol(app):
    for server in (True, False):
        exchange(app, server)
    check_upgrades(app)
    for data in [
        b"\xc1\x00", b"\x83\x00", b"\x80\x00", b"\x09\x00", b"\x89\x7e",
        b"\x81\x80", b"\x82\x7e\x00\x7d", b"\x82\x7f" + (65535).to_bytes(8, "big"),
        b"\x82\x7f" + (4194305).to_bytes(8, "big"),
        b"\x82\x7f" + (1 << 63).to_bytes(8, "big"),
        b"\x88\x01", b"\x88\x02\x03\xed", b"\x88\x03\x03\xe8\xff",
        b"\x81\x02\xc0\xaf", b"\x01\x01\xf0\x80\x00",
        b"\x01\x01x\x82\x00", b"\x02\x01x\x80\x7f" + (4194304).to_bytes(8, "big"),
    ]:
        with peer(app, False, "invalid") as (conn, _, upgrade):
            conn.sendall(upgrade + data)
    with peer(app, True, "invalid") as (conn, stream, upgrade):
        conn.sendall(upgrade)
        accepted(stream)
        conn.sendall(b"\x81\x00")
    print("WebSocket handshakes, masking, fragmentation, receive resumption and frame bounds passed")
