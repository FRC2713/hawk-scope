"""Locate the locked Hoot decoder source already fetched by Cargo."""

import json
import subprocess
from pathlib import Path


def hoot_source_dir():
    metadata = subprocess.check_output(
        ["cargo", "metadata", "--format-version", "1", "--locked", "--offline",
         "--filter-platform", "host-tuple"],
        cwd=Path(__file__).resolve().parents[1],
    )
    package = next(p for p in json.loads(metadata)["packages"] if p["name"] == "hoot-polars")
    return Path(package["manifest_path"]).parent
