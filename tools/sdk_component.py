# SPDX-License-Identifier: GPL-3.0-only
"""Create separately downloadable targets pinned by the native portable kit."""

from pathlib import Path
import shutil
import tempfile

from package_portable_release import HOSTS, inspect_kit, sha256
import sdk_archive


def dependency(kit, name):
    files = list((kit / "stdlib-deps").glob(f"lib{name}-*.rlib"))
    if len(files) != 1:
        raise ValueError(f"expected exactly one {name} library, received {files}")
    return files[0]


def package(stage, archive, manifest):
    # The base kit pins the component before the kit itself is archived.
    # The separate inventory verifies repeat installs without a download.
    items = {}
    for file in sorted(stage.rglob("*")):
        name = file.relative_to(stage).as_posix()
        if file.is_symlink() or any(c in name for c in "\n\r\\:"):
            raise ValueError(f"unsupported component path {name!r}")
        if not file.is_dir():
            items[name] = file
    sdk_archive.tar_gz(archive, items, executable=False)
    inventory = [f"{sha256(file)}  {name}\n" for name, file in items.items()]
    manifest.write_bytes((f"{sha256(archive)}  {archive.name}\n" + "".join(inventory)).encode())
    print(f"Packaged {len(inventory)} files for {archive.name}")


def distribute(kit, host, output, component, assemble):
    inspect_kit(kit, host)
    if (kit / "components" / component).exists():
        raise ValueError("build components for a clean kit before installation")
    name = f"rustv-{HOSTS[host]}-{component}.tar.gz"
    output.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=output) as temp:
        work = Path(temp)
        stage = work / "package"
        stage.mkdir()
        assemble(kit, host, stage, work)
        package(stage, work / name, work / f"{component}.sha256")
        (work / name).replace(output / name)
        (kit / "components").mkdir(exist_ok=True)
        shutil.copy2(work / f"{component}.sha256", kit / f"components/{component}.sha256")
