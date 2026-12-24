# SPDX-License-Identifier: GPL-3.0-only
"""Check option and result aggregation with typed errors and empty inputs."""
from pathlib import Path
import tempfile

from module_examples import ROOT, examples, program

with tempfile.TemporaryDirectory() as directory:
    work = Path(directory)
    program(work, ROOT / "tests/programs/language/outcome_pairs.rv", "combine\nid=8 3 2 4\n")
    count = sum(examples(work, module, 8) for module in ["option", "result"])
print(f"Option and result pairs, collection, partition and {count} examples passed")
