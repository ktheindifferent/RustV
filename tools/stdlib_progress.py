# SPDX-License-Identifier: GPL-3.0-only
"""List dependencies still resolved by the standard library, including optional targets."""
import argparse
import json
import subprocess
from collections import defaultdict
from pathlib import Path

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
    if args.json:
        print(json.dumps(report, indent=2))
        return
    for name, owners in report["direct"].items():
        print(f"{name:30}  {', '.join(owners)}")
    print(f'{len(report["direct"])} direct external names, '
          f'{sum(map(len, report["resolved"].values()))} external package versions in the full graph.')


if __name__ == "__main__":
    main()
