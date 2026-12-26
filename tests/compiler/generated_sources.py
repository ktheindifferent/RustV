# SPDX-License-Identifier: GPL-3.0-only
"""Exercise the real Make rules with a tiny compiler and SDK in isolation."""
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import build_portable_sdk
import package_native_sdk

ENV = {k: v for k, v in os.environ.items() if k not in ("MAKEFLAGS", "MFLAGS", "MAKELEVEL")}


def source_inputs():
    # Follow both includes and out-of-line modules, including cfg-specific
    # sources. A host-only dep-info file would miss the other platforms.
    found = set()
    queue = [ROOT / "stdlib/lib.rs"]
    while queue:
        path = queue.pop()
        if path in found:
            continue
        found.add(path)
        code = path.read_text(encoding="utf-8")
        for name in re.findall(r'include!\("([^"]+\.rs)"\)', code):
            queue.append((path.parent / name).resolve())
        modules = re.findall(
            r'^(?:#\[path = "([^"]+)"\]\s*)?(?:pub(?:\(crate\))? )?mod (\w+);', code, re.M)
        for override, name in modules:
            if override:
                child = path.parent / override
            else:
                folder = path.parent if path.stem in ("lib", "mod") else path.with_suffix("")
                child = folder / (name + ".rs")
                if not child.is_file():
                    child = folder / name / "mod.rs"
            queue.append(child.resolve())
    expected = {str(p.relative_to(ROOT)) for p in found if p.parent == ROOT / "bootstrap"}
    runtime, core, adapters, outputs, support = subprocess.check_output(
        ["make", "-s", "-f", "Makefile", "-f", "-", "source-inputs"],
        cwd=ROOT, env=ENV, text=True, input=(
            "source-inputs:\n"
            "\t$(info $(RUNTIME_SOURCES))\n"
            "\t$(info $(CORE_FILES))\n"
            "\t$(info $(filter stdlib/modules/%.rs,$(SDK_INPUTS)))\n"
            "\t$(info $(CORE_MODULES))\n"
            "\t$(info $(SDK_SUPPORT))\n")).splitlines()
    assert set(runtime.split()) == expected, set(runtime.split()) ^ expected
    native = {Path(output).stem for output in outputs.split()}
    portable = set(build_portable_sdk.CORE_MODULES)
    assert len(portable) == len(build_portable_sdk.CORE_MODULES)
    assert native - portable == {"http", "mssql"} and not portable - native, native ^ portable

    with tempfile.TemporaryDirectory(prefix="RustV native SDK ") as temp:
        work = Path(temp)
        generated = set()

        def record(name, sources, *options):
            assert name not in generated, name
            for source in sources:
                assert source.is_file(), source
            generated.add(name)
            (work / (name + ".rs")).touch()

        package_native_sdk.generate_native(work, record, "core")
        assert generated == {"scanner", "sdk_image", "mount_table"}, generated
        generated.clear()
        package_native_sdk.generate_native(work, record, "gitbox")
        required = native | {Path(output).stem for output in support.split()}
        assert required <= generated, required - generated

    # A new subdirectory must still participate in incremental builds.
    files = {p.relative_to(ROOT).as_posix() for p in (ROOT / "core").rglob("*.rv")}
    assert set(core.split()) == files, set(core.split()) ^ files
    modules = ROOT / "stdlib/modules"
    sources = {p.relative_to(ROOT).as_posix() for p in modules.rglob("*.rs")
               if not p.is_relative_to(modules / "tests")}
    assert sources <= set(adapters.split()), sources - set(adapters.split())


def copy_rules(root):
    shutil.copyfile(ROOT / "Makefile", root / "Makefile")
    shutil.copytree(ROOT / "mk", root / "mk")


def visual_interface(root):
    # The two outputs are hashed into sdk.version. A fresh temporary source
    # directory on each invocation must leave those hashes unchanged.
    build = root / "build"
    build.mkdir()
    (root / "tools").mkdir()
    copy_rules(root)
    (root / "tools/lantern_interface.py").write_text(
        """print('include!("lantern_api.rs"); pub const SOURCE: &str = file!();')\n""")
    (build / "lantern_api.rs").write_text("pub const API: &str = file!();\n")
    outputs = [build / f"librustv_visual_check.{ext}" for ext in ("rmeta", "rlib")]

    def compile_pair():
        subprocess.run(["make", "-s", "-o", "build/lantern_api.rs", "-o", "build/librustv_lantern.rlib",
                        "build/librustv_visual_check.rlib"], cwd=root, env=ENV, check=True, timeout=30)
        assert not list(build.glob(".rustv-interface.*"))
        return [path.read_bytes() for path in outputs]

    first = compile_pair()
    for path in outputs:
        path.unlink()
    assert compile_pair() == first
    assert all(b".rustv-interface." not in blob for blob in first)


def exercise(root):
    for folder in ("build", "core", "tools"):
        (root / folder).mkdir()
    copy_rules(root)
    source = root / "core/graph.rv"
    source.write_text("one")
    driver = root / "build/rustv0"
    driver.write_text("""#!/usr/bin/env python3
from pathlib import Path
import sys
source = Path(sys.argv[2])
assert sys.argv[1] == "emit-module" and sys.argv[3] == "-o"
with open("events", "a") as log:
    log.write("emit ")
value = source.read_text()
Path(sys.argv[4]).write_text(value)
if value == "fail":
    sys.exit(1)
if value == "edit":
    source.write_text("two")
""")
    driver.chmod(0o755)
    (root / "tools/build_std.py").write_text("""from pathlib import Path
import os
with open("events", "a") as log:
    log.write("build ")
for name in ("libcore.rlib", "sdk-deps.list"):
    dest = Path("build") / name
    dest.write_text(Path("build/graph.rs").read_text())
    os.utime(dest, (1, 1))  # Cargo can return an old library from its cache.
""")
    runtime = root / "runtime.rs"
    runtime.touch()
    output = root / "build/graph.rs"
    compiled = root / "build/libcore.rlib"

    def make(expected, fail=False):
        log = root / "events"
        log.write_text("")
        command = ["make", "-s", "-j2", "build/libcore.rlib", "build/sdk-deps.list",
                   "RUST_HOST=test", "COMPILER_SOURCES=", "SDK_INPUTS=runtime.rs", "CORE_MODULES=build/graph.rs",
                   "SDK_ARTIFACTS=build/libcore.rlib build/sdk-deps.list", "SDK_SUPPORT=",
                   "-o", "build/toolchain.id"]
        result = subprocess.run(command, cwd=root, env=ENV, text=True, capture_output=True, timeout=30)
        assert bool(result.returncode) == fail, result
        assert log.read_text().split() == expected.split(), (log.read_text(), expected, result)
        assert not list((root / "build").glob(".graph.rs.*"))
        return result.stderr

    make("emit build")
    before = output.stat()
    make("")
    (root / "mk/check/standard.mk").touch()
    make("")
    (root / "mk/library.mk").touch()
    make("emit")
    make("")
    driver.touch()
    make("emit")
    assert before.st_ino == output.stat().st_ino and before.st_mtime_ns == output.stat().st_mtime_ns
    make("")
    source.write_text("fail")
    make("emit", fail=True)
    make("emit", fail=True)
    assert output.read_text() == compiled.read_text() == "one"
    source.write_text("edit")
    make("emit build")
    assert compiled.read_text() == "edit"
    make("emit build")
    assert compiled.read_text() == "two"
    make("")
    runtime.touch()
    make("build")
    compiled.unlink()
    make("build")
    output.unlink()
    make("emit build")
    make("")

    # A primary source can move without changing the generated filename.
    # Duplicate basenames must fail before the compiler is invoked.
    nested = root / "core/family/codec/graph.rv"
    nested.parent.mkdir(parents=True)
    nested.write_text("three")
    error = make("", fail=True)
    assert "core/graph.rv" in error and "core/family/codec/graph.rv" in error, error
    source.unlink()
    make("emit build")
    assert compiled.read_text() == "three"
    make("")


source_inputs()
with tempfile.TemporaryDirectory(prefix="RustV visual interface ") as work:
    visual_interface(Path(work))
with tempfile.TemporaryDirectory(prefix="RustV generated sources ") as work:
    exercise(Path(work))
print("Generated sources retain timestamps and recover from failures, concurrent edits and missing outputs")
