"""Shared release metadata; Cargo and the .NET launcher must agree."""
import tomllib
from pathlib import Path
from xml.etree import ElementTree

ROOT = Path(__file__).resolve().parents[1]
PACKAGE = "dotnet-pretty"


def package_version(root=ROOT):
    with (root / "Cargo.toml").open("rb") as file:
        version = tomllib.load(file)["workspace"]["package"]["version"]
    project = ElementTree.parse(root / "dotnet/Pretty.Tool/Pretty.Tool.csproj")
    if project.findtext("./PropertyGroup/PackageId") != PACKAGE:
        raise ValueError("Unexpected .NET tool package ID")
    if project.findtext("./PropertyGroup/Version") != version:
        raise ValueError("Rust and NuGet versions differ")
    return version
