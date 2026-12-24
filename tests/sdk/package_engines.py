"""Check the full SDK packager excludes the unused vulnerable executable."""
import io
from pathlib import Path
import runpy
import shutil
import tarfile
import tempfile
from unittest.mock import patch

source = Path(__file__).resolve().parents[2] / "tools/package_engines.py"


def add_file(archive, name, data):
    member = tarfile.TarInfo(name)
    member.size = len(data)
    archive.addfile(member, io.BytesIO(data))


with tempfile.TemporaryDirectory() as temp:
    root = Path(temp)
    (root / "tools").mkdir()
    (root / "build").mkdir()
    script = root / "tools/package_engines.py"
    shutil.copyfile(source, script)
    with tarfile.open(root / "build/rustv-linux-sdk.tar.gz", "w:gz") as archive:
        add_file(archive, "VERSION", b"fixture")

    def build_image(command, check):
        assert check and command[:3] == ["docker", "buildx", "build"]
        destination = command[command.index("--output") + 1].removeprefix("type=tar,dest=")
        with tarfile.open(destination, "w") as archive:
            for name in ("./usr/bin/pdfdetach", "./bin/pdfdetach",
                         "./usr/bin/pdftotext", "./usr/share/doc/pdfdetach"):
                add_file(archive, name, name.encode())

    with patch("subprocess.run", side_effect=build_image):
        runpy.run_path(str(script), run_name="__main__")

    with tarfile.open(root / "build/rustv-linux-full-sdk.tar.gz", "r:gz") as archive:
        names = set(archive.getnames())
        assert "VERSION" in names
        assert "engines/usr/bin/pdfdetach" not in names
        assert "engines/bin/pdfdetach" not in names
        assert archive.extractfile("engines/usr/bin/pdftotext").read() == b"./usr/bin/pdftotext"
        assert archive.extractfile("engines/usr/share/doc/pdfdetach").read() == b"./usr/share/doc/pdfdetach"
