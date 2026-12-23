# SPDX-License-Identifier: GPL-3.0-only
"""Check inventories against actual imports, emitted modules and the reference."""
from collections import Counter
import json
from pathlib import Path
import re
import subprocess
from tempfile import TemporaryDirectory

from module_examples import ROOT, STAGES


def command(driver, *args, success=True):
    result = subprocess.run([driver, *args], text=True, encoding="utf-8",
                            capture_output=True, timeout=90)
    assert result.returncode == (0 if success else 1), (driver, args, result)
    return result.stdout if success else result.stderr


def dependencies(name):
    # Independent check from the RustV imports, including aliases and
    # the stats module's self-import for its host functions.
    needed = {name}
    visited = set()
    while needed - visited:
        item = min(needed - visited)
        visited.add(item)
        sources = [ROOT / "core" / (item + ".rv")]
        if item in ("bytes", "text"):
            sources.append(ROOT / "core/byte_search.rv")
        if item == "text":
            sources.append(ROOT / "core/text_case.rv")
            sources.append(ROOT / "core/text_views.rv")
            sources.append(ROOT / "core/decimal.rv")
            sources.append(ROOT / "core/decimal_shortest.rv")
            sources.append(ROOT / "core/text_decimal.rv")
        if item == "bytes":
            sources.extend(ROOT / "core" / part for part in ("byte_runs.rv", "byte_segments.rv", "utf8_decode.rv"))
        if item == "music":
            sources.append(ROOT / "core/notes.rv")
        if item == "random":
            sources.extend([ROOT / "core/random_draw.rv", ROOT / "core/seeded.rv"])
        for path in sources:
            if path.exists():
                needed.update(re.findall(r"^use std (\w+)", path.read_text(), re.M))
    return sorted(needed)


def emitted(output, expected):
    data = output.read_text(encoding="utf-8")
    names = re.findall(r"^pub mod (\w+) \{", data, re.M)
    assert Counter(names) == Counter(["rustv", *expected]), (names, expected)
    return data


guide = (ROOT / "docs/embedded.md").read_text(encoding="utf-8")
table = guide.split("| Task | Available imports |", 1)[1].split("\n\n", 1)[0]
documented = sorted(re.findall(r"\(api/(\w+)\.md", table))
web = (ROOT / "web/lib.rs").read_text(encoding="utf-8")
# The runner routes console or Lantern entry points outside use std.
exports = sorted(set(re.findall(r"^pub mod (\w+)", web, re.M)) - {"prelude", "lantern", "runner"})
with TemporaryDirectory(prefix="RustV module inventories ") as tmp:
    work = Path(tmp)
    path = work / "imports.rv"
    output = work / "library.rs"
    previous = None
    for stage in STAGES:
        profiles = json.loads(command(stage, "--modules", "--json"))
        assert set(profiles) == {"native", "synchronous", "compiledWeb"}
        for key, options in (("native", []), ("synchronous", ["--sync"]), ("compiledWeb", ["--web"])):
            actual = command(stage, "--modules", *options).splitlines()
            assert actual == profiles[key] == sorted(set(actual)), (stage, key)
        imports = Counter(profiles["synchronous"])
        links = Counter(documented)
        assert imports == links, (
            stage, "docs/embedded.md", "missing", sorted((imports - links).elements()),
            "extra", sorted((links - imports).elements()))
        assert profiles["compiledWeb"] == exports, profiles["compiledWeb"]
        assert set(exports) | set(documented) <= set(profiles["native"])
        for args in (["--web", "--sync"], ["--unknown"], ["--json", "--json"]):
            assert "usage: rustv --modules" in command(stage, "--modules", *args, success=False)

        def translate(names, valid=True):
            path.write_text("".join(f"use std {name};\n" for name in names) + "fn probe() {}\n", encoding="utf-8")
            return command(stage, "emit-sync", path, "-o", output, success=valid)

        for name in profiles["native"]:
            if name in documented:
                translate([name])
                emitted(output, dependencies(name))
            else:
                error = translate([name], False)
                assert f"use std {name};" in error and "--modules --sync" in error, (name, error)
        translate(documented)
        combined = emitted(output, documented)
        assert previous is None or combined == previous
        previous = combined
        translate(reversed(documented))
        assert emitted(output, documented) == combined

        path.write_text("use lantern;\nfn probe() {}\n", encoding="utf-8")
        command(stage, "emit-sync", path, "-o", output)
        emitted(output, ["lantern", "grid", "math", "random", "seq"])

    output.write_text(previous, encoding="utf-8")
    subprocess.run(["rustc", "--edition=2021", "--crate-type=lib", "--emit=metadata",
                    "-Dwarnings", output], cwd=work, check=True, timeout=90)
print(f"Checked {len(profiles['native'])} standard imports, {len(documented)} embedded and {len(exports)} compiled web modules")
