"""Install only from the built package and exercise the dotnet pretty command."""
import argparse
import os
import subprocess
import tempfile
from pathlib import Path

from release_metadata import PACKAGE, package_version

parser = argparse.ArgumentParser()
parser.add_argument("feed", type=Path)
args = parser.parse_args()
feed = args.feed.resolve()

with tempfile.TemporaryDirectory() as directory:
    root = Path(directory)
    tools = root / "tools"
    config = root / "NuGet.Config"
    config.write_text(
        '<?xml version="1.0" encoding="utf-8"?>'
        '<configuration><packageSources><clear/></packageSources></configuration>',
        encoding="utf-8",
    )
    env = dict(os.environ)
    env["PATH"] = str(tools) + os.pathsep + env["PATH"]
    env["NUGET_PACKAGES"] = str(root / "packages")
    subprocess.run(
        ["dotnet", "tool", "install", PACKAGE, "--tool-path", str(tools),
         "--version", package_version(), "--add-source", str(feed), "--configfile", str(config)],
        check=True, cwd=root, env=env,
    )

    def pretty(*arguments, expected=0):
        result = subprocess.run(["dotnet", "pretty", *arguments], cwd=root, env=env)
        if result.returncode != expected:
            raise RuntimeError(f"expected exit {expected}, got {result.returncode}")

    file = root / "sample.cs"
    original = b"class C\n{\nint X;\n}\n"
    formatted = b"class C\n{\n    int X;\n}\n"
    file.write_bytes(original)
    pretty("--version")
    pretty("--check", str(file), expected=1)
    assert file.read_bytes() == original
    pretty(str(file))
    assert file.read_bytes() == formatted
    pretty("--check", str(file))
    file.write_bytes(b"class C {")
    pretty(str(file), expected=2)
    assert file.read_bytes() == b"class C {"
