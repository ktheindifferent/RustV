# SPDX-License-Identifier: GPL-3.0-only
"""Compare structured causes with the text API using offline, local fixtures."""
import errno
import json
import os
from pathlib import Path
import socket
import subprocess
import tempfile
import time

from module_examples import ROOT, STAGES, SUFFIX
from library_reference import run_reference


def check(driver, cwd, *args):
    return subprocess.check_output([driver, *args], cwd=cwd, text=True, timeout=120)


for driver in STAGES:
    with tempfile.TemporaryDirectory(prefix="RustV system errors ") as folder:
        work = Path(folder)
        data = work / "data"
        data.write_bytes(b"hi")
        denied = work / "private"
        denied.write_text("permission fixture")
        application = work / ("reader" + SUFFIX)
        check(driver, work, "build", ROOT / "tests/programs/runtime/detailed_errors.rv", "-o", application)
        args = [application]
        # Reserve the address through both the program and the native probe.
        with socket.socket() as peer:
            peer.bind(("127.0.0.1", 0))
            (work / "endpoint").write_text("127.0.0.1:" + str(peer.getsockname()[1]))
            if os.name == "posix" and os.geteuid() != 0:
                denied.chmod(0)
                args.append("permission-test")
            before = set(work.iterdir())
            try:
                start = time.monotonic()
                run = subprocess.run(args, cwd=work, timeout=35, capture_output=True, text=True)
                assert run.returncode == 0, run
                if run.stdout == "deadline\ndetailed errors\n":
                    # A host can drop connections to a non-listening port.
                    # Only accept this if the OS independently does the same.
                    assert time.monotonic() - start >= 10, run
                    try:
                        with socket.create_connection(peer.getsockname(), timeout=5):
                            raise AssertionError("unexpected local server")
                    except socket.timeout:
                        print("Native loopback probe confirmed the connect timeout")
                else:
                    code = errno.WSAECONNREFUSED if os.name == "nt" else errno.ECONNREFUSED
                    assert run.stdout == f"{code}\ndetailed errors\n", run
            finally:
                denied.chmod(0o600)
            assert set(work.iterdir()) == before | {work / "target"}
        lint = work / "lint.rv"
        lint.write_text("""use std io;
struct Query(int value);
impl Query { fn fetch(self) -> result<int> { ok(self.value) } }
fn identity<T>(T v) -> T { v }
fn read() -> result<int> { ok(1) }
fn main() -> result<unit> {
    io.open(path("absent"));
    read();
    identity(read());
    Query(2).fetch();
    let _ = read();
    let _ignored = io.open(path("absent"));
    if let ok(value) = read() { print(int_text(value)); }
    let _ = read()?;
    ok(())
}
""")
        report = json.loads(check(driver, work, "lint", "--json", lint))
        assert [(item["line"], item["code"], item["fixable"]) for item in report] == [
            (n, "unused-result", False) for n in (7, 8, 9, 10)], report
        migration = lint.read_text()
        for site in ("io.open(path(\"absent\"));", "read();", "identity(read());", "Query(2).fetch();"):
            migration = migration.replace("    " + site, "    let _ = " + site)
        lint.write_text(migration)
        assert json.loads(check(driver, work, "lint", "--json", "--deny-warnings", lint)) == []
        if driver == STAGES[-1]:
            for module, title, expected in [
                ("error", "Identify a system failure", "missing input\n"),
                ("io", "Handle open and commit failures", "saved\n"),
                ("fs", "Read bytes with a structured error", "two bytes\n"),
                ("net", "Recognize a socket failure", "peer closed\n"),
            ]:
                run_reference(driver, work, module, {title: expected})
print("Typed file and TCP failures, preserved causes, timeout, EOF and explicit discards passed")
