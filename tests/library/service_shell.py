# SPDX-License-Identifier: GPL-3.0-only
"""Test the Windows Shell ABI in a scratch folder using the offline SDK mirror."""
import os
from pathlib import Path
import subprocess
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parents[2]
BUILD = ROOT / "build"


def main():
    if os.name != "nt":
        return
    mirror = BUILD / "registry"
    packages = tomllib.loads((ROOT / "stdlib/Cargo.lock").read_text(encoding="utf-8"))["package"]
    modules = tomllib.loads((ROOT / "stdlib/modules/Cargo.toml").read_text(encoding="utf-8"))
    windows = modules["target"]["cfg(windows)"]["dependencies"]["windows-sys"]
    version = windows["version"].lstrip("=")
    link = next(p["version"] for p in packages if p["name"] == "windows-link")
    with tempfile.TemporaryDirectory(prefix="shell-", dir=BUILD) as tmp:
        work = Path(tmp)

        def rustc(*args):
            subprocess.run(["rustc", "--edition=2021", *args], cwd=work, check=True, timeout=120)

        rustc("--crate-type=rlib", "--crate-name=windows_link",
              mirror / f"windows-link-{link}/src/lib.rs")
        configs = []
        for flag in ["Win32", "Win32_System", "Win32_UI", "Win32_Foundation",
                     "Win32_UI_Shell", "Win32_System_Com"]:
            configs.extend(["--cfg", f'feature="{flag}"'])
        rustc("--crate-type=rlib", "--crate-name=windows_sys", *configs,
              "--extern", "windows_link=libwindows_link.rlib", mirror / f"windows-sys-{version}/src/lib.rs")
        (work / "check.rs").write_text("#[path = r\"" + str(ROOT / "stdlib/modules/platform/service_shell.rs") +
                                       "\"]\nmod shell;\n", encoding="utf-8")
        rustc("--test", "-L", ".", "--extern", "windows_sys=libwindows_sys.rlib",
              "check.rs", "-o", "check.exe")
        subprocess.run([work / "check.exe"], cwd=work, check=True, timeout=30)


if __name__ == "__main__":
    main()
