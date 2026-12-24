# SPDX-License-Identifier: GPL-3.0-only
"""Replay the same draws through the native SDK and standalone Rust hosts."""
from pathlib import Path
from tempfile import TemporaryDirectory

from module_examples import ROOT, STAGES, program, run

with TemporaryDirectory() as directory:
    work = Path(directory)
    for stage in STAGES:
        assert run(work, ROOT / "tests/programs/math/random_stream.rv", stage) == ""
    program(work, ROOT / "tests/programs/math/seeded.rv", "seeded\n")
    print("Native entropy, bounded draws, shared cursors, sampling, shuffling and noise passed")
