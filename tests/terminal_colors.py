# SPDX-License-Identifier: GPL-3.0-only
"""Compare terminal foreground sequences byte for byte, including legacy widths."""
from pathlib import Path
import subprocess
import tempfile

from module_examples import STAGES, SUFFIX

CLIENT = r'''
use std terminal;
use std io;

fn main() -> result<unit> {
    print(terminal.reset_foreground());
    while let some(line) = io.read_line()? {
        if text_byte_at(line, 0) == 64 {
            let parts = text_split(line, " ");
            match terminal.rgb(parse_int(parts[1])?, parse_int(parts[2])?, parse_int(parts[3])?) {
                ok(value) { print(value); }
                err(message) { print(message); }
            }
        } else {
            print(option_unwrap_or(terminal.foreground(line), "-"));
        }
    }
    ok(())
}
'''


def cases():
    for i, name in enumerate("black red green yellow blue magenta cyan white".split()):
        yield name, f"\x1b[{30 + i}m"
        yield "bright " + name, f"\x1b[{90 + i}m"
    yield "purple", "\x1b[35m"
    yield "#+A+f+0", "\x1b[38;2;10;15;0m"
    for bad in ("Red", "bright purple", " red", "grey", "reset", "?", "λ", "#",
                "#123", "#abcd", "#fffffff", "#aaxxff", "#F+DDFF", "#ff00é", "#00 000"):
        yield bad, "-"
    for x in range(256):
        red, green, blue = x, (53 * x + 17) % 256, 255 - x
        yield f"#{red:02X}{green:02x}{blue:02X}", f"\x1b[38;2;{red};{green};{blue}m"
        yield f"@ {red} {green} {blue}", f"\x1b[38;2;{red:03};{green:03};{blue:03}m"
    for i in range(3):
        channels = [0] * 3
        channels[i] = 256 if i != 1 else 2**64 - 1
        yield "@ " + " ".join(map(str, channels)), "terminal color channels must be in 0..=255"


def test(folder):
    source = folder / "colors.rv"
    program = folder / ("colors" + SUFFIX)
    source.write_text(CLIENT, encoding="utf-8")
    samples = list(cases())
    data = "".join(line + "\n" for line, _ in samples)
    for driver in STAGES:
        subprocess.run([driver, "build", source, "-o", program], check=True, timeout=180)
        output = subprocess.check_output([program], input=data, encoding="utf-8", timeout=30).splitlines()
        assert output[0] == "\x1b[39m"
        for (line, want), found in zip(samples, output[1:], strict=True):
            assert found == want, (driver, line, want, found)
        print(driver.name, len(samples) + 1, "ANSI color sequences and errors passed")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        test(Path(tmp).resolve())
