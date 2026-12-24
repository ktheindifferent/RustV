# SPDX-License-Identifier: GPL-3.0-only
"""Compare development metadata, public install instructions and the pinned SDKs."""
import argparse
from pathlib import Path
import re
import tomllib
import urllib.request

from language_sdk import BASELINES, HOSTS, ROOT


def read(name):
    return (ROOT / name).read_text(encoding="utf-8")


def check(published=False):
    version = read("VERSION").strip()
    assert re.fullmatch(r"\d+\.\d+\.\d+(-dev)?", version)
    changelog = read("CHANGELOG.md")
    releases = re.findall(r"^## \[([0-9.]+)\]\(https://github.com/ktheindifferent/RustV/releases/tag/v\1\)", changelog, re.M)
    stable = releases[0]
    first = next(line for line in changelog.splitlines() if line.startswith("## "))
    if version.endswith("-dev"):
        assert first == f"## Unreleased — {version}", first
        assert tuple(map(int, version[:-4].split("."))) > tuple(map(int, stable.split(".")))
    else:
        assert first.startswith(f"## [{version}]") and version == stable, first
    manifest = tomllib.loads(read("tools/rust-import/Cargo.toml"))
    packages = tomllib.loads(read("tools/rust-import/Cargo.lock"))["package"]
    assert manifest["package"]["version"] == version
    assert [p["version"] for p in packages if p["name"] == "rustv-import"] == [version]
    assert f"    version={stable}\n" in read("install.sh")
    assert f"$Version = '{stable}'" in read("install.ps1")
    guide = read("README.md")
    root = "https://github.com/ktheindifferent/RustV/releases"
    assert f"{root}/tag/v{stable}" in guide
    for name in ("install.sh", "install.ps1"):
        assert f"https://raw.githubusercontent.com/ktheindifferent/RustV/v{stable}/{name}" in guide
    for name in ("install.sh", "install.ps1", "SHA256SUMS"):
        assert f"{root}/download/v{stable}/{name}" in guide
    assert f"RustV {stable} downloads" in read("docs/portable-sdk.md")
    assert f"rustv {stable}`" in read("docs/getting-started.md")
    assert f"[{stable}]({root}/tag/v{stable})" in read("PROJECT-CONTEXT/development.md").split("## Release boundaries")[-1]
    names = {f"rustv-{host}-portable-sdk" + (".zip" if host.startswith("windows-") else ".tar.gz")
             for host in HOSTS.values()}
    for baseline in BASELINES:
        assert baseline in releases
        lines = Path(__file__).with_name(f"portable-{baseline}.sha256").read_text(encoding="utf-8").splitlines()
        assert len(lines) == len(names) and {line[66:] for line in lines} == names
        assert all(re.fullmatch("[a-f0-9]{64}  [^ ]+", line) for line in lines)
        if published:
            with urllib.request.urlopen(f"{root}/download/v{baseline}/SHA256SUMS", timeout=60) as src:
                checksums = src.read().decode("utf-8").splitlines()
            for line in lines:
                assert checksums.count(line) == 1, line[66:]
    print(f"Checked {version} metadata, {stable} install links and {len(BASELINES)} six-host upgrade baselines")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--published", action="store_true", help="compare pins with published SHA256SUMS")
    check(parser.parse_args().published)
