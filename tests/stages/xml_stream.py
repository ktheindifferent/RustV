# SPDX-License-Identifier: GPL-3.0-only
"""Exercise RustV XML parsing across file blocks, aliases and read errors."""
from pathlib import Path
import subprocess
import tempfile

from module_examples import ROOT, STAGES, SUFFIX


def fixtures(work, split):
    start = b"\xef\xbb\xbf<?xml version='1.0'?><!DOCTYPE r [<!ENTITY name SYSTEM 'file:///unused'>]><!--"
    # Move each byte of the terminator across the end of a 32 KiB read.
    comment = start + b"x" * (32768 - len(start) - split) + b"-->"
    doc = comment + b'<r a="' + b">" * 65536 + b'">'
    doc += " α\r\n&amp;&#x41;&name;<![CDATA[".encode()
    doc += ("é" * 40000 + "<&>]]><子:字/></r  >").encode()
    (work / "events.xml").write_bytes(doc)
    (work / "errors.xml").write_bytes(b"<r>&bad&keep;\xff</other></r><resume/><end q='>")
    (work / "shared.xml").write_bytes(b"<a/><b/><c/><d/>")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="xml reader ") as directory:
        work = Path(directory)
        app = work / ("read" + SUFFIX)
        for driver in STAGES:
            subprocess.run([driver, "build", ROOT / "tests/programs/formats/xml_stream.rv", "-o", app],
                           cwd=work, check=True, timeout=180)
            for split in range(4):
                fixtures(work, split)
                subprocess.run([app, "files"], cwd=work, check=True, timeout=60)
        print("XML element names, shared events, block boundaries and malformed input passed")
