"""Exercise shared handles, atomic replacements and byte regexes."""
from pathlib import Path
import stat
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]
with tempfile.TemporaryDirectory() as tmp:
    work = Path(tmp)
    app = work / "swap"
    path = work / "input"
    link = work / "link"
    other = work / "discarded"
    expanded = work / "expanded"
    link.symlink_to(path)
    for stage in ("rustv0", "rustv1"):
        path.write_bytes(b"a.a.\0\0\xffA.\0")
        path.chmod(0o751)
        subprocess.run([ROOT / "build" / stage, "build", ROOT / "tests/programs/concurrency/streams.rv",
                        "-o", app], check=True)
        data = ("雪\r\r\nprivate\r\nend\r\r\n\n".encode() + b"a" * 65535 + b"\n"
                + (b"X" * 65536 + b"\n") * 2 + b"\xff\nxyz")
        redirected = subprocess.run([app], input=data, capture_output=True, check=True, timeout=15)
        assert redirected.stdout == b"name? secret\nemptyexactlargelimit\ninvalideofclosed\ndone\n", redirected
        assert not redirected.stderr, redirected
        # Split a scalar at the relay block boundary and retain embedded NULs.
        data = b"x" * 8191 + "雪\0".encode() * 18001 + b"\nsecond\n"
        (work / "relay").mkdir()
        relay = subprocess.run([app, "relay/stream"], cwd=work, input=data, capture_output=True,
                               check=True, timeout=15)
        assert relay.stdout == data and not relay.stderr, relay
        (work / "relay").rmdir()
        subprocess.run([app, path, link, other, expanded], check=True, timeout=15)
        assert path.read_bytes() == b"#a.\0\0\xff#\0!"
        assert stat.S_IMODE(path.stat().st_mode) == 0o751
        assert expanded.read_bytes() == b"$aa.\0\0\xff$A\0"
        assert link.is_symlink() and set(work.iterdir()) == {app, path, link, expanded}
