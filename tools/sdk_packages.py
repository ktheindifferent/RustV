# SPDX-License-Identifier: GPL-3.0-only
"""Read the SDK workspace package declarations once for builds and documentation."""

from pathlib import Path
import re
import tomllib

ROOT = Path(__file__).resolve().parents[1]


def _core_paths():
    # The build names modules and private fragments by stem. Keep the
    # index relative so isolated source and coverage builds can reuse it.
    files = {}
    for path in sorted((ROOT / "core").rglob("*.rv")):
        relative = path.relative_to(ROOT).as_posix()
        if path.stem in files:
            raise ValueError(f"Ambiguous core sources {files[path.stem]} and {relative}")
        files[path.stem] = relative
    return files


CORE_PATHS = _core_paths()


def core_source(stem, root=ROOT):
    return root / CORE_PATHS[stem]


def lantern_sources(root=ROOT):
    core = root / "core"
    yield core_source("lantern", root)
    yield from sorted((core / "lantern").glob("lantern_*.rv"))
    yield core / "lantern/texture_pixel.rv"


FILE_TIME_SOURCES = [core_source(name) for name in ("calendar", "utc", "entry_times")]
DIRECTORY_SOURCES = [core_source(name) for name in ("directory_batch", "entry_times")]
COMPRESSION_SOURCES = [core_source(name)
                       for name in ("checksum", "deflate", "inflate", "gzip_write", "gzip_read")]
ZIP_SOURCES = [core_source("zip_" + part) for part in ("layout", "writer", "reader")]
LIBRARY_ARCHIVE_SOURCES = ZIP_SOURCES + [
    core_source(name) for name in ("digest_blocks", "sha256", "sha256_api", "library_archive")]


def declarations(directory):
    for path in sorted(directory.glob("*/Cargo.toml")):
        with path.open("rb") as source:
            manifest = tomllib.load(source)
        package = manifest["package"]
        name = package["name"]
        if (not re.fullmatch("[a-z][a-z0-9_]*", name) or path.parent.name != name
                or manifest.get("lib", {}).get("name", name) != name):
            raise ValueError(f"{path}: expected matching directory, package and library identifiers")
        info = package.get("metadata", {}).get("rustv", {})
        for key in ("portable", "release"):
            if not isinstance(info.get(key, False), bool):
                raise ValueError(f"{path}: {key} must be a boolean")
        if info.get("release") and not info.get("portable"):
            raise ValueError(f"{path}: a portable release package needs portable = true")
        if "guide" in info and (not isinstance(info["guide"], str) or not info["guide"].strip()):
            raise ValueError(f"{path}: expected an API guide category")
        yield name, info


WORKSPACE = dict(declarations(ROOT / "stdlib/packages"))
PORTABLE = {name for name, info in WORKSPACE.items() if info.get("portable")}
RELEASE = {name for name, info in WORKSPACE.items() if info.get("release")}
GUIDES = {name: info["guide"] for name, info in WORKSPACE.items() if "guide" in info}
