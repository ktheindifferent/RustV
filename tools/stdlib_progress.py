# SPDX-License-Identifier: GPL-3.0-only
"""Measure RustV function definitions and the remaining standard library dependencies."""
import argparse
import json
import subprocess
from collections import defaultdict
from pathlib import Path

import docs_api

ROOT = Path(__file__).resolve().parents[1]


def inventory(graph):
    members = set(graph["workspace_members"])
    direct = defaultdict(set)
    external = defaultdict(set)
    for package in graph["packages"]:
        if package["source"]:
            external[package["name"]].add(package["version"])
        if package["id"] in members:
            for dep in package["dependencies"]:
                if dep["source"]:
                    direct[dep["name"]].add(package["name"])
    return {
        "direct": {name: sorted(owners) for name, owners in sorted(direct.items())},
        "resolved": {name: sorted(versions) for name, versions in sorted(external.items())},
    }


def functions():
    """Count explicit source bodies. A RustV body can still call a host operation."""
    rustv = set()
    modules = defaultdict(set)
    for entry in docs_api.collect(rustv_functions=rustv):
        if entry["platform"] != "standard":
            continue
        module, name = entry["name"].split(".")
        if name[0].islower():
            modules[module].add(entry["name"])
    if not rustv <= set().union(*modules.values()):
        raise ValueError("RustV export missing from the standard library catalog")
    return {
        module: {"rustv": sorted(names & rustv), "other": sorted(names - rustv)}
        for module, names in sorted(modules.items())
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args()
    graph = json.loads(subprocess.check_output([
        "cargo", "metadata", "--manifest-path", ROOT / "stdlib/Cargo.toml",
        "--config", ROOT / "build/vendor.toml", "--all-features", "--format-version=1",
        "--locked", "--offline",
    ], cwd=ROOT))
    report = inventory(graph)
    report["functions"] = functions()
    if args.json:
        print(json.dumps(report, indent=2))
        return
    groups = report["functions"]
    counts = [(len(info["rustv"]), len(info["other"])) for info in groups.values()]
    authored = sum(n for n, _ in counts)
    total = sum(n + m for n, m in counts)
    complete = sum(1 for _, m in counts if not m)
    partial = sum(1 for n, m in counts if n and m)
    print(f"{authored} of {total} public std functions ({authored / total:.1%}) have RustV source bodies.")
    print(f"Of {len(groups)} std modules, {complete} define all public functions in RustV and {partial} mix sources.")
    print("Excludes constructors, built-ins, engine bindings and SDK packages. Bodies may call host code.\n")
    for name, owners in report["direct"].items():
        print(f"{name:30}  {', '.join(owners)}")
    print(f'{len(report["direct"])} direct external names, '
          f'{sum(map(len, report["resolved"].values()))} external package versions in the full graph.')


if __name__ == "__main__":
    main()
