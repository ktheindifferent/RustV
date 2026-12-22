# SPDX-License-Identifier: GPL-3.0-only
"""Discover and run RustV contract suites against a source SDK."""
import argparse
import json
import os
from pathlib import Path
import re
import signal
import subprocess
import sys
import tempfile
import time

import stdlib_progress

ROOT = Path(__file__).resolve().parents[1]
TESTS = ROOT / "tests/contracts"
BUILD = ROOT / "build/contracts"
MAX_INT = (1 << 64) - 1
# Ignore comments and strings when counting explicit calls. Conservatively
# skip interpolations too. Only a call in a module's own suite counts.
NON_CODE = re.compile(r'//[^\n]*|"(?:\\.|[^"\\])*"')
CASE = re.compile(r"^fn (test_\w+)\(\)", re.M)
DECLARATION = re.compile(r"^(?:pub )?fn (\w+)\b", re.M)


def compiler_functions():
    """Pair function names with the source line intervals used by LCOV."""
    spans = {}
    for path in sorted((ROOT / "compiler").glob("*.rv")):
        source = path.read_text(encoding="utf-8")
        functions = list(DECLARATION.finditer(source))
        for i, match in enumerate(functions):
            stop = functions[i + 1].start() if i + 1 < len(functions) else len(source)
            name = match[1]
            if name in spans:
                raise ValueError(f"duplicate compiler function {name}")
            spans[name] = (path, source.count("\n", 0, match.start()) + 1,
                           source.count("\n", 0, stop) + 1)
    return spans


def catalog():
    public = {key: set(group["rustv"]) for key, group in stdlib_progress.functions().items()}
    compiler = compiler_functions()
    suites = []
    seen = set()
    covered = set()
    for path in sorted(TESTS.glob("*/*.rv")):
        area = path.parent.name
        name = f"{area}.{path.stem}"
        source = NON_CODE.sub('""', path.read_text(encoding="utf-8"))
        cases = CASE.findall(source)
        if not cases or not re.fullmatch(r"(stdlib|compiler|language)\.[a-z][a-z0-9_]*", name):
            raise ValueError(f"invalid or empty contract suite {path}")
        for case in cases:
            if case in seen:
                raise ValueError(f"duplicate case {case}")
            seen.add(case)
        calls = set()
        if area == "compiler":
            direct = set(re.findall(r"(?<![\w.])(\w+)\s*\(", source))
            calls = {"compiler." + fn for fn in direct & compiler.keys()}
        elif area == "stdlib":
            mod = path.stem
            for module, alias in re.findall(r"\buse std (\w+)(?: as (\w+))?;", source):
                if module == mod:
                    pattern = rf"\b{alias or mod}\.(\w+)\s*(?:::<|\()"
                    calls |= {f"{mod}.{fn}" for fn in re.findall(pattern, source)} & public.get(mod, set())
        covered.update(calls)
        suites.append(dict(name=name, source=path.relative_to(ROOT).as_posix(),
                           cases=cases, calls=sorted(calls)))
    std = set().union(*public.values())
    frontend = {"compiler." + name for name in compiler}
    return dict(suites=suites, stdlib=len(std), compiler=len(frontend),
                missing=sorted((std | frontend) - covered))


def compiler_coverage(report):
    """Only count production lines inside compiler/, never the harness."""
    files = {}
    lines = branches = hits = taken = 0
    current = None
    for row in report.read_text(encoding="utf-8").splitlines():
        if row.startswith("SF:"):
            path = Path(row[3:]).resolve()
            current = files.setdefault(path, set()) if path.parent == ROOT / "compiler" else None
        elif current is not None:
            if row.startswith("DA:"):
                number, count = map(int, row[3:].split(","))
                lines += 1
                if count:
                    hits += 1
                    current.add(number)
            elif row.startswith("BRDA:"):
                branches += 1
                taken += row.rsplit(",", 1)[-1] not in ("-", "0")
    missed = [name for name, (path, start, end) in compiler_functions().items()
              if not any(start <= n < end for n in files.get(path, ()))]
    return dict(lines=lines, hit=hits, branches=branches, taken=taken, missed=sorted(missed))


def invoke(command, work, env, timeout):
    """Set a deadline for the driver and the test processes it starts."""
    with tempfile.TemporaryFile(dir=work) as log:
        proc = subprocess.Popen(command, stdin=subprocess.DEVNULL, stdout=log,
                                stderr=subprocess.STDOUT, cwd=work, env=env,
                                start_new_session=os.name == "posix")
        try:
            proc.wait(timeout)
        except BaseException as exc:
            if os.name == "posix":
                try:
                    os.killpg(proc.pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass
            else:
                proc.kill()
            proc.wait()
            if not isinstance(exc, subprocess.TimeoutExpired):
                raise
            log.write(f"\nTimed out after {timeout}s\n".encode())
        log.seek(0)
        return proc.returncode, read_results(log)


def read_results(log):
    # Keep a single trial number per process, even on a long run. A compiler
    # error or interrupted test has no status line, so retain its output too.
    results = {}
    details = ""
    trial = None
    for raw in log:
        line = raw.decode("utf-8", "replace").rstrip("\r\n")
        if line.startswith("RustV line coverage"):
            break
        marker = re.fullmatch(r"RustV trial (\d+)", line)
        status = re.fullmatch(r"(ok|FAILED)  (test_\w+)(?: \(defined at .*)?", line)
        if marker:
            trial = marker[1]
        elif status:
            ok = status[1] == "ok"
            results[status[2]] = dict(passed=ok, trial=None if ok else trial,
                                      detail="" if ok else (details + line)[-4096:])
            trial = None
            details = ""
        elif not re.fullmatch(r"Running \d+ tests?", line):
            details = (details + line + "\n")[-4096:]
    if trial is not None:
        details += f"Last input {trial}\n"
    return results, details.strip()


def run_batch(suites, args):
    driver = ROOT / "build" / f"rustv{args.stage}"
    command = [driver, "test", TESTS / "support.rv"]
    measure = suites[0]["name"].startswith("compiler.")
    if measure:
        command.extend(sorted((ROOT / "compiler").glob("*.rv")))
    command.extend(ROOT / suite["source"] for suite in suites)
    env = dict(os.environ, RUSTV_SEED=str(args.seed), RUSTV_CASES=str(args.cases),
               RUSTV_TRIAL_TRACE="1")
    env.pop("RUSTV_REPLAY", None)
    if args.replay is not None:
        env["RUSTV_REPLAY"] = str(args.replay)
    coverage = None
    with tempfile.TemporaryDirectory(dir=BUILD) as tmp:
        work = Path(tmp)
        env["TMPDIR"] = tmp
        if measure:
            command.extend(["--lcov", work / "compiler.info"])
        code, (results, details) = invoke(command, work, env, args.timeout)
        if measure and (work / "compiler.info").is_file():
            coverage = compiler_coverage(work / "compiler.info")
    expected = {case for suite in suites for case in suite["cases"]}
    problem = ""
    if (results.keys() != expected or (code and all(r["passed"] for r in results.values()))
            or (measure and coverage is None)):
        problem = details or f"Incomplete runner output (exit {code})"
    for suite in suites:
        suite["results"] = {key: results[key] for key in suite["cases"] if key in results}
        suite["error"] = problem
        suite["passed"] = not problem and all(row["passed"] for row in suite["results"].values())
    return coverage


def select(suites, names):
    selected = []
    for name in names:
        if not any(s["name"] == name or s["name"].startswith(name + ".") for s in suites):
            raise ValueError(f"unknown suite {name}")
    for s in suites:
        if not names or s["name"] in names or s["name"].split(".")[0] in names:
            selected.append(s)
    return selected


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("suites", nargs="*", help="area or suite, e.g. compiler stdlib.bytes")
    parser.add_argument("--list", action="store_true", help="show inventory without running tests")
    parser.add_argument("--strict", action="store_true", help="require all std and compiler functions")
    parser.add_argument("--json", action="store_true")
    parser.add_argument("--stage", choices=(0, 1, 2), type=int, default=1)
    parser.add_argument("--seed", type=int, default=42)
    parser.add_argument("--cases", type=int, default=64, help="generated trials per property")
    parser.add_argument("--replay", type=int, help="run just this input in each property")
    parser.add_argument("--timeout", type=int, default=180, help="seconds per compile-and-test batch")
    args = parser.parse_args()
    if not 0 <= args.seed <= MAX_INT or args.replay is not None and not 0 <= args.replay <= MAX_INT:
        parser.error("seed and replay input must fit unsigned 64-bit integers")
    if not 1 <= args.cases <= 100000 or not 1 <= args.timeout <= 3600:
        parser.error("choose 1..100000 cases and 1..3600 seconds")
    if args.strict and args.suites:
        parser.error("--strict requires the full inventory")
    report = catalog()
    try:
        suites = select(report["suites"], args.suites)
    except ValueError as exc:
        parser.error(str(exc))
    report.update(suites=suites, seed=str(args.seed), trials=args.cases, stage=args.stage,
                  replay=None if args.replay is None else str(args.replay))
    success = bool(suites) and not (args.strict and report["missing"])
    if not args.json:
        print(f'{report["stdlib"]} std and {report["compiler"]} compiler functions, '
              f'{len(report["missing"])} without direct calls in the full inventory', flush=True)
        if args.strict and report["missing"]:
            print("Missing:", ", ".join(report["missing"]))
    if args.list:
        if not args.json:
            for s in suites:
                print(f'{s["name"]:30} {len(s["cases"]):3} tests, {len(s["calls"]):3} direct calls')
    else:
        BUILD.mkdir(exist_ok=True, parents=True)
        start = time.monotonic()
        for area in ("compiler", "language", "stdlib"):
            group = [s for s in suites if s["name"].startswith(area + ".")]
            size = 8 if area == "stdlib" else len(group) + 1
            for offset in range(0, len(group), size):
                batch = group[offset:offset + size]
                coverage = run_batch(batch, args)
                if coverage:
                    report["coverage"] = coverage
                    if args.strict and coverage["missed"]:
                        success = False
                    if not args.json:
                        print("Compiler lines {hit}/{lines}, branches {taken}/{branches}".format(**coverage))
                        if coverage["missed"] and args.strict:
                            print("No compiler line hit:", ", ".join(coverage["missed"]))
                for s in batch:
                    success &= s["passed"]
                    if args.json:
                        continue
                    print("ok    " if s["passed"] else "FAILED", s["name"], flush=True)
                    if s["error"]:
                        print(s["error"])
                    for case, result in s["results"].items():
                        if not result["passed"]:
                            print(result["detail"])
                            if result["trial"] is not None:
                                print(f'Replay: python3 tools/contracts.py {s["name"]} --stage {args.stage} '
                                      f'--replay {result["trial"]}')
        report["seconds"] = round(time.monotonic() - start, 3)
        passed = sum(r["passed"] for s in suites for r in s["results"].values())
        total = sum(len(s["cases"]) for s in suites)
        if not args.json:
            print(f'{passed}/{total} tests passed in {report["seconds"]}s')
    if args.json:
        print(json.dumps(report))
    return 0 if success else 1


if __name__ == "__main__":
    sys.exit(main())
