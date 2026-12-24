# SPDX-License-Identifier: GPL-3.0-only
"""Check legacy schedule reads, rollback and removal in a disposable home."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

ROOT = Path(__file__).resolve().parents[2]


def wait_for(path):
    deadline = time.monotonic() + 15
    while not path.exists():
        assert time.monotonic() < deadline, path
        time.sleep(0.02)


def check(driver, home):
    binary = home / ("timer.exe" if os.name == "nt" else "timer")
    subprocess.run([driver, "build", "--sdk-only", ROOT / "tests/programs/storage/service_schedule.rv", "-o", binary],
                   check=True, cwd=ROOT, timeout=240)
    env = dict(os.environ, HOME=str(home), RUSTV_TIMER_TEST=str(home),
               XDG_DATA_HOME=str(home), XDG_CONFIG_HOME=str(home / "config"),
               APPDATA=str(home / "AppData"), LOCALAPPDATA=str(home / "AppData"))
    root = home / "rustv/services/timer-test"
    schedule = root / "schedule.json"

    def call(action, success=True):
        p = subprocess.run([binary, action], cwd=home, env=env, capture_output=True,
                           text=True, timeout=16)
        assert (p.returncode == 0) == success, (action, p)
        return p.stdout.strip() if success else p.stderr

    assert call("status") == "not installed"
    call("start", False)
    old = dict(executable=str(binary), cwd=str(home), args=["first", "", "a\\b", "雪"],
               first=31536000, interval=23)
    valid = json.dumps(old, ensure_ascii=False, separators=(",", ":"))
    schedule.write_text(valid, encoding="utf8")
    assert call("status") == "stopped (every 23 seconds)"
    for data in (valid[:-1], valid + "[]", valid.replace("23}", "0}"),
                 valid.replace("23}", "1.0}"), valid.replace("23}", "-1}"),
                 valid.replace("23}", "18446744073709551616}"),
                 valid.replace('["first"', '[true'), valid.replace('"cwd"', '"cwd2"'),
                 valid[:-1] + ',"\\u0063wd":"duplicate"}'):
        schedule.write_text(data, encoding="utf8")
        call("status", False)
        call("start", False)
    schedule.write_text(valid[:-1] + ',"login_entry":null,"new":{"more":[1,true]}}', encoding="utf8")
    assert call("status") == "stopped (every 23 seconds)"
    assert "failed to start" in call("fail", False)
    assert json.loads(schedule.read_bytes()) == old
    if os.name == "posix":
        assert "failed to start" in call("login", False)
        entry = (home / "Library/LaunchAgents/org.rustv.timer-test.plist" if sys.platform == "darwin"
                 else home / "config/autostart/rustv-timer-test.desktop")
        assert not entry.exists()
        assert json.loads(schedule.read_bytes()) == old
    call("remove")
    assert not schedule.exists()
    call("fail", False)
    assert not schedule.exists()
    try:
        call("install")
        wait_for(home / "started")
        saved = json.loads(schedule.read_bytes())
        assert saved["args"] == ["job", 'a "line"\nwith 雪']
        assert saved["first"] == 0 and saved["interval"] == 1
        assert "login_entry" not in saved and Path(saved["cwd"]).samefile(home)
        assert (home / "started").read_bytes() == saved["args"][1].encode()
        assert call("status") == "active (every 1 seconds)"
        call("start")
        # The job is still waiting. Only a spawn holds the control lock.
        call("remove")
        assert not schedule.exists() and not (home / "done").exists()
        assert call("status") == "not installed"
    finally:
        (home / "finish").touch()
        if schedule.exists():
            call("remove")
    wait_for(home / "done")
    wait_for(root / "last-run")
    assert not (home / "duplicate").exists()
    call("remove")
    print(driver.name, "checked legacy schedules, startup rollback and removal during a job")


if __name__ == "__main__":
    drivers = list(map(Path, sys.argv[1:])) or [ROOT / "build/rustv2"]
    for compiler in drivers:
        with tempfile.TemporaryDirectory(prefix="timer test ", dir=ROOT / "build") as folder:
            check(compiler.resolve(), Path(folder))
