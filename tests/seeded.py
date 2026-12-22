# SPDX-License-Identifier: GPL-3.0-only
"""Replay the same draws through the native SDK and standalone Rust hosts."""
from pathlib import Path
from tempfile import TemporaryDirectory

from module_examples import ROOT, program

with TemporaryDirectory() as directory:
    program(Path(directory), ROOT / "tests/seeded.rv", "seeded\n")
    print("Seeded draws, sampling, shuffling and noise passed")
