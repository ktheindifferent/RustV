# SPDX-License-Identifier: GPL-3.0-only
"""Exercise all three station projects outside the checkout."""
from hashlib import sha256
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import time

from application_bundle import extract
from module_examples import ROOT, STAGES, SUFFIX

STATIONS = ROOT / "examples/stations"
REPORT = "lake,1\npine,2\nhill,missing\n"
EMPTY = "hill,missing\nlake,missing\npine,missing\n"
BAD = 'Error: CSV record 3 field "humidity_pct": expected an integer\n'


def run(driver, work, *args, status=0):
    proc = subprocess.run([driver, *args], cwd=work, text=True, encoding="utf-8",
                          capture_output=True, timeout=240)
    assert proc.returncode == status, (args, proc)
    return proc.stdout if status == 0 else proc.stdout + proc.stderr


def writer(driver, work):
    target = work / "report.csv"
    target.write_text("previous\n")
    project = STATIONS / "publish"
    trace = work / "schedule.txt"
    assert "1 passed" in run(driver, work, "test", "--record-time", trace, project)
    history = trace.read_text()
    assert "0 event writer-paused" in history and "30000 event writer-expired" in history
    replay = run(driver, work, "test", "--replay-time", trace, "--repeat", "10", project)
    assert "10 times" in replay and "1 passed" in replay

    resume = work / "resume"
    sample = work / "tasks.json"
    proc = subprocess.Popen([driver, "run", "--tasks", sample, project, "--",
                             STATIONS / "data/current.csv", target, resume],
                            cwd=work, text=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    try:
        end = time.monotonic() + 180
        while time.monotonic() < end:
            if proc.poll() is not None:
                raise AssertionError(proc.communicate())
            if sample.exists():
                tasks = json.loads(sample.read_text())["tasks"]
                waits = [t["wait"] for t in tasks if t["wait"]]
                if any(w["operation"] == "task.send" and w["site"]["function"] == "feed"
                       and w["queued"] == w["capacity"] == 1 for w in waits):
                    break
            time.sleep(.05)
        else:
            raise AssertionError("producer did not wait on a full queue")
        display = run(driver, work, "tasks", sample)
        assert "queue 1/1" in display and "in feed" in display, display
        assert target.read_text() == "previous\n"
    finally:
        resume.touch()
        stdout, stderr = proc.communicate(timeout=90)
    assert proc.returncode == 0 and stdout == "published\n" and not stderr, (stdout, stderr)
    assert target.read_text() == REPORT and json.loads(sample.read_text())["finished"]
    saved = target.read_bytes()
    problem = run(driver, work, "run", project, "--", STATIONS / "data/malformed.csv", target, status=1)
    assert BAD.strip() in problem and target.read_bytes() == saved, problem


def upgrade(driver, work):
    client = work / "old client"
    shutil.copytree(STATIONS / "client", client)

    def install(source, alias, *options):
        archive = work / (source + ".zip")
        run(driver, work, "library", "export", STATIONS / source, "-o", archive)
        pin = sha256(archive.read_bytes()).hexdigest()
        run(driver, work, "library", "import", archive, "--sha256", pin, "--as", alias, *options, client)

    install("legacy", "sensors")
    install("network", "network")
    data = client / "readings.csv"
    shutil.copyfile(STATIONS / "data/old.csv", data)
    assert "1 passed" in run(driver, client, "test", "--locked")
    before = client / "vendor/readings-1.0.0/package"
    diff = run(driver, work, "api", "diff", "--json", before, STATIONS / "readings", status=1)
    assert diff.lstrip().startswith("{"), diff
    changes = {(c["code"], c["symbol"]) for c in json.loads(diff)["changes"]}
    assert {("renamed-argument", "station.valid"), ("removed", "station.Reading.humidity")} <= changes
    install("readings", "sensors", "--replace")
    assert "humidity" in run(driver, client, "test", "--locked", status=1)
    test = client / "main_test.rv"
    test.write_text(test.read_text().replace("humidity: 100", "percent: 100"))
    for version in ("old", "current"):
        shutil.copyfile(STATIONS / f"data/{version}.csv", data)
        assert "1 passed" in run(driver, client, "test", "--locked")
        assert run(driver, client, "run", "--locked", "--", data) == "hill\n"


def bundle(driver, work):
    archive = work / "station report.zip"
    run(driver, work, "bundle", STATIONS / "report", "-o", archive)
    target = work / "delivered application"
    extract(archive, target)
    env = {k: v for k, v in os.environ.items() if not k.startswith(("RUST", "CARGO", "LD_", "DYLD_"))}
    env["PATH"] = ""
    for name, status, output, error in (("old", 0, REPORT, ""), ("current", 0, REPORT, ""),
                                        ("malformed", 1, "", BAD), ("", 0, EMPTY, "")):
        source = (STATIONS / f"data/{name}.csv").read_text() if name else ""
        actual = subprocess.run([target / ("report" + SUFFIX)], cwd=target, input=source, env=env,
                                capture_output=True, text=True, encoding="utf-8", timeout=30)
        assert (actual.returncode, actual.stdout, actual.stderr) == (status, output, error), actual


if __name__ == "__main__":
    for stage in STAGES:
        with tempfile.TemporaryDirectory(prefix="station demo ") as tmp:
            for check in (writer, upgrade, bundle):
                check(stage, Path(tmp))
                print(stage.name, check.__name__, "passed", flush=True)
