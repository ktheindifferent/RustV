# SPDX-License-Identifier: GPL-3.0-only
"""Check each SDK clock against Gregorian dates and exact integer milliseconds."""
from datetime import date, datetime, timedelta
from pathlib import Path
import random
import subprocess
import tempfile

from module_examples import STAGES, SUFFIX

CLIENT = r'''
use std io;
use std time;

fn main() -> result<unit> {
    let now = time.now_rfc3339()?;
    if time.format_rfc3339(time.parse_rfc3339(now)?)? != now { return err("clock"); }
    loop {
        let some(row) = io.read_line()? else { break; };
        if text_byte_at(row, 0) == 64 {
            let args = text_split(row, " ");
            let seconds = parse_int(args[1])?;
            let nanos = parse_int(args[2])?;
            match time.format_utc(seconds, nanos) {
                ok(stamp) { print(stamp); }
                err(problem) { print(problem); }
            }
        } else {
            match time.parse_rfc3339(row) {
                ok(ms) {
                    let stamp = time.format_rfc3339(ms)?;
                    print(f"{ms} {stamp}");
                }
                err(problem) { print(problem); }
            }
        }
    }
    ok(())
}
'''


def samples():
    epoch = datetime(1970, 1, 1)
    zero = "0 1970-01-01T00:00:00.000Z"
    for stamp in ["1969-12-31T23:00:00-01:00", "1969-12-31 23:59:00−00:01",
                  "1970-01-01t00:00:00.000999999999z", "1970-01-01T23:59:00+23:59"]:
        yield stamp, zero
    for stamp, error in [
        ("", "premature end of input"),
        ("1970-01-01T00:00:00", "premature end of input"),
        ("1970-01-01T00:00:00.00+04:", "premature end of input"),
        ("1970-01-01T00:00:00+0400", "input contains invalid characters"),
        ("1970-01-01T00:00:00.Z", "input contains invalid characters"),
        ("1970-01-01T00:00:00Z ", "trailing input"),
        ("2100-02-29T00:00:00Z", "input is out of range"),
        ("1970-01-01T00:00:00+24:00", "input is out of range"),
        ("1970-01-01T00:00:00+00:60", "input is out of range"),
        ("1970-01-01T00:00:60Z", "Unix milliseconds cannot represent a leap second"),
        ("0000-01-01T00:00:00+23:59", "time precedes Unix epoch"),
        ("1970-01-01T00:00:00+00:01", "time precedes Unix epoch"),
        ("9999-12-31T23:59:59-00:01", "time outside RFC 3339 year range"),
        ("@ 18446744073709551615 0", "time outside RFC 3339 year range"),
        ("@ 0 1000000000", "expected nanoseconds below one second"),
    ]:
        yield stamp, error
    rng = random.Random(3339)
    end = (date.max - epoch.date()).days
    for day in [0, 58, 59, 789, 11016, end, *(rng.randrange(end) for _ in range(3000))]:
        seconds = day * 86400 + rng.randrange(86400)
        stamp = epoch + timedelta(seconds=seconds)
        places = rng.choice([0, 3, 6, 9])
        nanos = rng.randrange(10**places) * 10**(9-places)
        digits = next(n for n in (0, 3, 6, 9) if nanos % 10**(9-n) == 0)
        fraction = "." + f"{nanos:09}"[:digits] if digits else ""
        yield f"@ {seconds} {nanos}", stamp.isoformat() + fraction + "+00:00"
        offset = rng.randrange(-1439, 1440) if day < end else 0
        local = stamp + timedelta(minutes=offset)
        sign = "-" if offset < 0 else "+"
        zone = f"{sign}{abs(offset)//60:02}:{abs(offset)%60:02}"
        ms = seconds * 1000 + nanos // 10**6
        yield local.isoformat() + fraction + zone, f"{ms} {stamp.isoformat()}.{ms%1000:03}Z"


def test(folder):
    source = folder / "clock.rv"
    program = folder / ("clock" + SUFFIX)
    source.write_text(CLIENT, encoding="utf-8")
    cases = list(samples())
    data = "".join(row + "\n" for row, _ in cases)
    for driver in STAGES:
        subprocess.run([driver, "build", source, "-o", program], check=True, timeout=180)
        output = subprocess.check_output([program], input=data, encoding="utf-8", timeout=60)
        for (row, expected), actual in zip(cases, output.splitlines(), strict=True):
            assert expected == actual, (driver.name, row, expected, actual)
        print(driver.name, len(cases), "timestamp conversions passed")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        test(Path(tmp).resolve())
