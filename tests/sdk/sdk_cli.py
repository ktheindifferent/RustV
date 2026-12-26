"""Run the public command, hash and stream APIs on real byte streams and paths."""
from pathlib import Path
import os
import re
import shutil
import subprocess
import tempfile


def shell_checks(app, work):
    """Exercise the generated registrations in clean shells when installed."""
    def run(shell, *argv):
        return subprocess.check_output([shell, *argv], cwd=work, text=True, timeout=30).splitlines()

    for shell, name in (("bash", "bash"), ("zsh", "zsh"), ("fish", "fish"), ("pwsh", "powershell")):
        if not shutil.which(shell):
            continue
        script = work / {"zsh": "_rv-notes", "pwsh": "notes.ps1"}.get(shell, "notes." + shell)
        script.write_bytes(subprocess.check_output([app, name], timeout=15))
        if shell == "bash":
            lines = run(shell, "--noprofile", "--norc", "-c", r"""
                set -eu
                source "$1"
                spec=$(complete -p rv-notes)
                fn=${spec#* -F }
                fn=${fn%% *}
                COMP_WORDS=(rv-notes --style open read list --)
                COMP_CWORD=5
                "$fn"
                printf '%s\n' "${COMPREPLY[@]}"
                for spelling in --format --fmt -s; do
                    COMP_WORDS=(rv-notes "$spelling" = j)
                    COMP_CWORD=3
                    "$fn"
                    printf '%s\n' "${COMPREPLY[@]}"
                done
            """, "bash", script)
            assert lines.count("json") == 3 and "--all" in lines and "--style" not in lines, lines
        elif shell == "zsh":
            lines = run(shell, "-f", "-c", r"""
                autoload -Uz compinit
                fpath=("$PWD" $fpath)
                compinit -D -i
                [[ $_comps[rv-notes] == _rv-notes ]] || exit 1
                function compadd { shift 3; printf '%s\n' "$@" }
                words=(rv-notes --style open read list --)
                CURRENT=$#words
                _rv-notes
                words=(rv-notes --fmt j)
                CURRENT=$#words
                _rv-notes
            """)
            assert "--all" in lines and "json" in lines and "blue sky" in lines, lines
        elif shell == "fish":
            lines = run(shell, "--no-config", "-c", """
                source notes.fish
                complete -C 'rv-notes --style open read list --'
                complete -C 'rv-notes --format=j'
                complete -C 'rv-notes --fmt '
            """)
            names = [line.split("\t", 1)[0] for line in lines]
            assert "--all" in names and "--format=json" in names and "can't" in names, names
        else:
            lines = run(shell, "-NoProfile", "-NonInteractive", "-Command", """
                $ErrorActionPreference = 'Stop'
                . ./notes.ps1
                function rv-notes { }
                foreach ($line in 'rv-notes --style open read list --', 'rv-notes --format=j', 'rv-notes --fmt ') {
                    (TabExpansion2 $line $line.Length).CompletionMatches.CompletionText
                }
            """)
            assert "--all" in lines and "--format=json" in lines and "'can''t'" in lines, lines


ROOT = Path(__file__).resolve().parents[2]

guide = (ROOT / "docs/capabilities.md").read_text(encoding="utf-8")
catalog = guide.split("| Task | Standard modules |", 1)[1].split("\n\n", 1)[0]
documented = sorted(re.findall(r"\[(\w+)\]\(api/\1\.md\)", catalog))

with tempfile.TemporaryDirectory() as tmp:
    work = Path(tmp)
    data = work / os.fsdecode(b"test-\xff")
    data.write_bytes(b"one\r\n\nlast")
    for name in ["rustv0", "rustv1"]:
        driver = ROOT / "build" / name
        modules = subprocess.check_output([driver, "--modules"], text=True).splitlines()
        assert modules == sorted(set(modules)), (name, modules)
        assert modules == documented, (name, modules, documented)
        assert {"binary", "cli", "graph", "hash", "http", "io", "iter", "ranges", "unicode"} <= set(modules), modules
        subprocess.run([driver, "run", ROOT / "tests/programs/runtime/cli_parser.rv"], cwd=work, check=True)
        app = work / "test"
        subprocess.run([driver, "build", ROOT / "tests/programs/runtime/cli_builders.rv", "-o", app], cwd=work, check=True)
        subprocess.run([app], cwd=work, check=True, timeout=15)
        if name == "rustv1":
            shell_checks(app, work)
        subprocess.run([driver, "build", ROOT / "tests/programs/runtime/sdk_cli.rv", "-o", app], check=True)
        files = [data]
        if os.name == "posix":
            # Preserve lone continuations, truncated scalars and a surrogate
            # after distinct native option prefixes, including embedded '='.
            for tail in (b"\x80", b"\xe2\x82", b"\xf0\x9f\x8d", b"\xed\xa0\x80=more"):
                sample = work / os.fsdecode(b"case = " + tail)
                sample.write_bytes(data.read_bytes())
                files.append(sample)
        for sample in files:
            arguments = [app, sample, "--long=" + str(sample), "-s" + str(sample)]
            result = subprocess.run(arguments, input=b"\0\xffA\0B", capture_output=True, timeout=15)
            assert (result.returncode, result.stdout, result.stderr) == (0, b"A\0B", b""), result
        subprocess.run([driver, "build", ROOT / "examples/checksum.rv", "-o", app], check=True)
        got = subprocess.check_output([app, "-b"], input=b"")
        assert got == b"af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262\n"
        assert subprocess.check_output([app, "-b", data]) == subprocess.check_output(
            [app, "-b", "-"], input=data.read_bytes())
        help_msg = subprocess.check_output([app, "--help"])
        assert b"Usage: checksum" in help_msg and b"--bare" in help_msg
        bad = subprocess.run([app, "--oops"], capture_output=True)
        assert bad.returncode == 2 and not bad.stdout and b"--oops" in bad.stderr, bad
