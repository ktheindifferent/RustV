# SPDX-License-Identifier: GPL-3.0-only
"""Check QR rendering, round trips, raster codecs and the documented examples."""
from pathlib import Path
import tempfile

from module_examples import ROOT, STAGES, examples, run


with tempfile.TemporaryDirectory(prefix="rustv-qr-") as directory:
    work = Path(directory)
    for stage in STAGES:
        for name in ("qr", "qr_render", "qr_encode", "qr_read", "qr_scan"):
            assert run(work, ROOT / f"tests/programs/formats/{name}.rv", stage) == ""
    count = examples(work, "qr", 3)
    print(f"QR and raster checks passed for {len(STAGES)} compiler stages and {count} examples")
