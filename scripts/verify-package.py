"""Fail CI if any advertised native target is absent from the package."""
import sys
from pathlib import Path
from zipfile import ZipFile

package = Path(sys.argv[1])
with ZipFile(package) as archive:
    names = archive.namelist()
    for rid in ("linux-x64", "linux-arm64", "osx-x64", "osx-arm64", "win-x64", "win-arm64"):
        exe = "pretty.exe" if rid.startswith("win-") else "pretty"
        suffix = f"/native/{rid}/{exe}"
        if not any(name.endswith(suffix) and archive.getinfo(name).file_size > 0 for name in names):
            raise SystemExit(f"Package lacks {suffix}")
