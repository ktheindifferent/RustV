# SPDX-License-Identifier: GPL-3.0-only
"""Same-named modules in sibling/transitive packages and their portable identities."""
from pathlib import Path
import json
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
drivers = [Path(s).resolve() for s in sys.argv[1:]] or [ROOT / f"build/rustv{i}" for i in range(3)]


def exercise(driver, root):
    app = root / "app"
    app.mkdir(parents=True)
    manifest = app / "RustV.toml"
    main = app / "main.rv"

    def run(*args, error=None, cwd=app):
        r = subprocess.run([driver, *args], cwd=cwd, text=True, capture_output=True, timeout=120)
        if error:
            assert r.returncode != 0 and error in r.stderr, (args, error, r)
            assert "__rv_local_" not in r.stderr, r
            return r.stderr
        assert r.returncode == 0, (args, r)
        return r.stdout

    for name, extra in [("east", 4), ("west", 7)]:
        folder = root / name
        (folder / "base").mkdir(parents=True)
        (folder / "base/lib.rv").write_text(f"module seed; pub const STEP: int = {extra};\n")
        (folder / "RustV.toml").write_text('[dependencies]\nbase = "base"\n')
        (folder / "parse.rv").write_text("""module config;
use local base.seed;
fn parse(int n) -> int { n + seed.STEP }
""")
        (folder / "lib.rv").write_text("""module config;
pub struct Settings(private int raw);
pub fn load(int n) -> Settings { Settings(parse(n)) }
pub fn read(Settings choice) -> int { choice.raw }
""")

    manifest.write_text('[dependencies]\neast = "../east"\nwest-kit = "../west"\n')
    good = """use local east.config as a;
use local "west-kit".config as b;
fn count(a.Settings left, b.Settings right) -> int { a.read(left) + b.read(right) }
fn main() {
    let home = a.load(1);
    let away = b.load(2);
    print(int_text(count(home, away)));
}
"""
    main.write_text(good)
    (app / "main_test.rv").write_text("""use local east.config as east;
use local "west-kit".config as west;
fn test_both() -> bool { count(east.load(1), west.load(2)) == 14 }
""")
    run("lock")
    lock = (app / "RustV.lock").read_text()
    assert "dependency east.base " in lock and "dependency west-kit.base " in lock, lock
    for args in [("check", "--fast"), ("check",), ("lint",), ("check", "--fast", "--json")]:
        run(*args, "--locked")
    assert "1 passed" in run("test", "--locked")
    assert run("run", "--locked") == "14\n"
    types = json.loads(run("types", "--json"))["bindings"]
    assert [t["type"] for t in types] == ["east.config.Settings", "west-kit.config.Settings"], types
    count, = json.loads(run("doc", "--json"))["items"]
    assert count["imports"] == {"a": "east.config", "b": "west-kit.config"}, count
    html = run("doc", "--stdout")
    for name in ["east", "west-kit"]:
        assert f'title="{name}.config.Settings"' in html, html
    assert "parse(" not in html
    main.write_text("use local config; fn main() {}")
    choices = 'use local east.config as alias; or use local "west-kit".config as alias;'
    run("check", "--fast", error=choices)
    main.write_text("use local seed; fn main() {}")
    run("check", "--fast", error="declare a direct dependency and qualify the import")
    for source, why in [
        (good.replace("east.config", "config"), "ambiguous module config"),
        (good.replace("east.config", "east.seed"), "dependency east has no module seed"),
        (good.replace("east.config", "other.config"), "unknown dependency other"),
        (good.replace("a.load(1)", "a.parse(1)"), "east.config.parse is private"),
        (good.replace("b.load(2)", "b.parse(2)"), "west-kit.config.parse is private"),
        (good.replace("count(home, away)", "count(away, home)"), "Settings"),
        (good.replace("b.read(right)", "right.raw"), "private"),
    ]:
        main.write_text(source)
        for mode in [["--fast"], []]:
            run("check", *mode, error=why)
    main.write_text(good)
    copied = root.parent / f"{driver.name} relocated"
    shutil.copytree(root, copied)
    assert run("run", "--locked", cwd=copied / "app") == "14\n"
    (copied / "west/base/lib.rv").write_text("module seed; pub const STEP: int = 8;")
    run("check", "--fast", "--locked", cwd=copied / "app", error="lib.rv")
    # Siblings cannot reach each other. Even a direct dependency cannot
    # access a private helper in another package's module with the same name.
    east = root / "east"
    parse = east / "parse.rv"
    previous = parse.read_text()
    parse.write_text("module config; use local peer.config as b; fn parse(int n) -> int { b.parse(n) }")
    run("check", "--fast", error="unknown dependency peer")
    (east / "RustV.toml").write_text('[dependencies]\nbase = "base"\npeer = "../west"\n')
    run("check", "--fast", error="config.parse is private")
    parse.write_text(previous)
    assert run("run") == "14\n"
    # Two paths to the same package share a single public type.
    manifest.write_text('[dependencies]\nwest = "../west"\nalso = "../west"\n')
    main.write_text(good.replace("east.config", "config").replace('"west-kit".config', 'also.config'))
    assert run("run") == "17\n"
    # A package's own declaration wins over an unqualified external name.
    (app / "lib.rv").write_text("module config; pub fn load(int n) -> int { n }")
    main.write_text("use local config; fn main() { print(int_text(config.load(3))); }")
    assert run("run") == "3\n"
    # A standalone dependency beside main.rv stays out of editable sources.
    (app / "helper.rv").write_text("module config; pub fn load(int n) -> int { n + 2 }")
    manifest.write_text('[dependencies]\nother = "helper.rv"\n')
    main.write_text("use local other.config; fn main() { print(int_text(config.load(3))); }")
    assert run("run") == "5\n"
    assert "dependency " in run("sources")
    manifest.write_text('[package]\nsources=["helper.rv"]\n[dependencies]\nother = "helper.rv"\n')
    run("check", "--fast", error="source belongs to two packages")


with tempfile.TemporaryDirectory(prefix="RustV packages ") as tmp:
    for driver in drivers:
        exercise(driver, Path(tmp) / driver.name)
print("Package imports, distinct types, privacy, locks, transitive aliases and relocation passed")
