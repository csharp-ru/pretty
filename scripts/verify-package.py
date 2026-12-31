"""Verify NuGet identity and the six native binaries before distribution."""
import argparse
from pathlib import Path
from xml.etree import ElementTree
from zipfile import ZipFile

from release_metadata import PACKAGE, package_version

RIDS = ("linux-x64", "linux-arm64", "osx-x64", "osx-arm64", "win-x64", "win-arm64")
TOOL_DIR = "tools/net10.0/any/"


def verify(package, version):
    if package.name != f"{PACKAGE}.{version}.nupkg":
        raise ValueError(f"Unexpected package filename: {package.name}")
    with ZipFile(package) as archive:
        names = archive.namelist()
        if len(names) != len(set(names)):
            raise ValueError("Duplicate entries in package")
        manifest = ElementTree.fromstring(archive.read(f"{PACKAGE}.nuspec"))
        if (manifest.findtext(".//{*}metadata/{*}id") != PACKAGE
                or manifest.findtext(".//{*}metadata/{*}version") != version):
            raise ValueError("Unexpected NuGet identity")
        for rid in RIDS:
            exe = "pretty.exe" if rid.startswith("win-") else "pretty"
            name = f"{TOOL_DIR}native/{rid}/{exe}"
            if name not in names or archive.getinfo(name).file_size == 0:
                raise ValueError(f"Package lacks {name}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("package", type=Path)
    args = parser.parse_args()
    verify(args.package, package_version())
    print(f"Verified {args.package.name}")
