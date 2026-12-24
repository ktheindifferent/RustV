# SPDX-License-Identifier: GPL-3.0-only
"""Check native argument expansion and the Windows parser on every build host."""
import os
from pathlib import Path
import subprocess
import tempfile

from module_examples import ROOT, STAGES, SUFFIX

CLIENT = """
use std cli;
use std fs;

fn main() -> int {
    let inputs = cli.repeat(cli.operand("input", "FILE", "Source files"));
    let spec = cli.command("probe", "", "Print paths", [inputs]);
    let ok(literal) = cli.parse(spec, [path("*.txt")]) else { return 1; };
    if cli.paths(literal, "input") != [path("*.txt")] { return 2; }
    match cli.parse_args(spec) {
        err(issue) { return cli.report(issue); }
        ok(m) {
            for file in cli.paths(m, "input") { print(fs.display(file)); }
            return 0;
        }
    }
}
"""


def native(folder):
    source = folder / "probe.rv"
    source.write_text(CLIENT, encoding="utf-8")
    program = folder / ("test program" + SUFFIX)
    names = ["Apple.TXT", "apple pie.txt", "f[1].txt", "é.txt"]
    for name in names + ["f1.txtx", "f[2].log", "É.bin"]:
        (folder / name).touch()
    (folder / "sub dir").mkdir()
    (folder / "sub dir" / "leaf.TXT").touch()
    for driver in STAGES:
        subprocess.run([driver, "build", source, "-o", program], check=True, timeout=180)
        # Explicit raw strings avoid the parent process quoting the patterns.
        if os.name == "nt":
            cases = [
                ('*.tXt "*.txt" [A-Z]pple.?xt', [*names, "*.txt", "Apple.TXT"]),
                ('"sub dir"\\*.txt "f[1]"* f"[2]".*', [r"sub dir\leaf.TXT", "f[1].txt", "f[2].log"]),
                ('missing* [] "?" [!] "two words"', ["missing*", "[]", "?", "[!]", "two words"]),
                ('É.* "é."* "[A-Z]"*', ["É.bin", "é.txt", "[A-Z]*"]),
            ]
            for raw, expected in cases:
                args = f'"{program}" {raw}'
                got = subprocess.check_output(args, executable=program, cwd=folder,
                                              encoding="utf-8", timeout=30)
                assert got.splitlines() == expected, (driver, raw, got, expected)
        else:
            args = ["*.txt", "sub dir/*.txt", "[A-Z]pple.*", "é.*", "two words"]
            got = subprocess.check_output([program, *args], cwd=folder, encoding="utf-8", timeout=30)
            assert got.splitlines() == args, (driver, got)
        print(driver.name, "native and explicit argument paths passed")


HOST = r'''
fn main() {
    use rustv::{rv_arguments, rv_expand, RvList};
    use std::path::PathBuf;
    let units = |s: &str| RvList::from_vec(s.encode_utf16().collect());
    let line = r#" "a b" "" q"[*?]"* x\"y "one""two a\\\"b c:\\ "*.txt" 星🌱* "#;
    let args = rv_arguments(units(line)).into_vec();
    let expected = [
        ("a b", None), ("", None), ("q[*?]*", Some("q[[][*][?][]]*")),
        ("x\"y", None), ("one\"two", None), ("a\\\"b", None), ("c:\\\\", None),
        ("*.txt", None), ("星🌱*", Some("星🌱*")),
    ];
    assert_eq!(args.len(), expected.len(), "{line}");
    for (arg, (raw, search)) in args.into_iter().zip(expected) {
        assert_eq!(arg.p_units.as_slice(), units(raw).as_slice(), "{raw}");
        assert_eq!(arg.p_pattern.as_deref(), search, "{raw}");
    }
    let raw = RvList::from_vec(vec![0xd800, 42, 0xdfff]);
    let arg = rv_arguments(raw.clone()).into_vec().pop().unwrap();
    assert_eq!(arg.p_units.as_slice(), raw.as_slice());
    assert_eq!(arg.p_pattern.as_deref(), Some("?*?"));
    let paths = rv_expand(
        units("app\t*.rv \"*.txt\" none* ["),
        |v| PathBuf::from(String::from_utf16(v.as_slice()).unwrap()),
        |p| RvList::from_vec(match p.as_str() {
            "*.rv" => vec!["A.rv".into(), "b.rv".into()],
            "none*" | "[" => vec![],
            _ => panic!("unexpected pattern {p}"),
        }),
    ).into_vec();
    assert_eq!(paths, ["app", "A.rv", "b.rv", "*.txt", "none*", "["].map(PathBuf::from));
}
'''


def parser(folder):
    output = folder / "arguments.rs"
    generated = []
    for driver in STAGES:
        subprocess.run([driver, "emit-sync", ROOT / "core/cli/windows_arguments.rv", "-o", output],
                       check=True, timeout=60)
        generated.append(output.read_bytes())
    assert len(set(generated)) == 1
    with output.open("a", encoding="utf-8") as file:
        file.write(HOST)
    binary = folder / ("arguments" + SUFFIX)
    subprocess.run(["rustc", "--edition=2021", output, "-o", binary], check=True, timeout=120)
    subprocess.run([binary], check=True, timeout=30)
    print("UTF-16 paths, wildcard quoting and expansion passed")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp).resolve()
        native(folder)
        if len(STAGES) == 3:
            parser(folder)
