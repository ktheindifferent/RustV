# SPDX-License-Identifier: GPL-3.0-only
"""Measure the queue loop with inspection disabled and enabled against an earlier SDK."""
import argparse
import json
import os
from pathlib import Path
import statistics
import subprocess
import tempfile
import time

ROOT = Path(__file__).resolve().parents[1]
PROGRAM = """use std task;

fn main() -> result<unit> {
    let channel: task.Channel<int> = task.channel_of(1)?;
    let mut total = 0;
    for n in 0..300000 {
        task.send(channel.sender, n)?;
        if let some(value) = task.receive(channel.receiver) {
            total += value;
        }
    }
    print(int_text(total));
    ok(())
}
"""


def measure(previous, current, samples):
    with tempfile.TemporaryDirectory(dir=ROOT / "build") as folder:
        scratch = Path(folder)
        source = scratch / "queue.rv"
        source.write_text(PROGRAM)
        versions = {}
        programs = {}
        for profile, driver in (("previous", previous), ("disabled", current)):
            binary = scratch / (profile + (".exe" if os.name == "nt" else ""))
            subprocess.run([driver, "build", "-O", source, "-o", binary], check=True, timeout=180)
            versions[profile] = subprocess.check_output([driver, "--version"], text=True).strip()
            programs[profile] = binary
        programs["enabled"] = programs["disabled"]
        output = scratch / "tasks.json"
        results = {name: [] for name in programs}
        for i in range(samples + 1):
            # Rotate run order to share warmup, thermal and machine load effects.
            order = list(programs)
            order = order[i % len(order):] + order[:i % len(order)]
            for name in order:
                env = os.environ.copy()
                env.pop("RUSTV_TASK_SNAPSHOT", None)
                if name == "enabled":
                    env["RUSTV_TASK_SNAPSHOT"] = str(output)
                start = time.perf_counter_ns()
                value = subprocess.check_output([programs[name]], env=env, timeout=120)
                elapsed = (time.perf_counter_ns() - start) / 1_000_000
                assert value.strip() == b"44999850000", value
                if name == "enabled":
                    assert json.loads(output.read_text())["finished"]
                    output.unlink()
                if i:
                    results[name].append(round(elapsed, 3))
        median = {k: statistics.median(v) for k, v in results.items()}
        return {"versions": versions, "round_trips": 300000, "samples_ms": results,
                "median_ms": median,
                "disabled_change_percent": round((median["disabled"] / median["previous"] - 1) * 100, 2)}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reference", type=Path, required=True)
    parser.add_argument("--driver", type=Path, default=ROOT / "build/rustv1")
    parser.add_argument("--samples", type=int, default=15)
    args = parser.parse_args()
    if args.samples < 1:
        parser.error("choose a positive number of samples")
    print(json.dumps(measure(args.reference.resolve(), args.driver.resolve(), args.samples), indent=2))
