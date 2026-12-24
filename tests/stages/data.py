# SPDX-License-Identifier: GPL-3.0-only
"""Check data modules and staged writes with all stages or a supplied SDK."""
from pathlib import Path
import struct
import subprocess
import tempfile

from module_examples import ROOT, STAGES, SUFFIX

for stage in STAGES:
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        app = work / ("test" + SUFFIX)
        (work / "bad").write_bytes(b'v,x\n1,"x\ny"\n2\n')
        (work / "saved").write_bytes(b"safe")
        for fixture, expected in (("data", b"3\n"), ("usage_patterns", b""),
                                  ("csv_bytes", b"CSV bytes ok\n"), ("csv_stream", b"")):
            subprocess.run([stage, "build", ROOT / f"tests/programs/formats/{fixture}.rv",
                            "-o", app], check=True, timeout=180)
            output = subprocess.check_output([app], cwd=work, timeout=20)
            assert output == expected, (stage, fixture, output)
        assert (work / "saved").read_bytes() == b"safe"
        assert (work / "rows").read_bytes() == b'v,x\n1,"x\ny"\n2,\xff\n'
        assert (work / "rows.idx").read_bytes() == struct.pack(">4Q", 0, 4, 12, 3)
        assert {p.name for p in work.iterdir()} == {"bad", "saved", "rows", "rows.idx", app.name}
