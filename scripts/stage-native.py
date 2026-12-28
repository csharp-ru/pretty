"""Stage a release binary for the .NET tool package."""
import argparse
import shutil
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
RIDS = ("linux-x64", "linux-arm64", "osx-x64", "osx-arm64", "win-x64", "win-arm64")

parser = argparse.ArgumentParser()
parser.add_argument("rid", choices=RIDS)
parser.add_argument("--target", help="Cargo target triple, if cross-compiling")
args = parser.parse_args()
name = "pretty.exe" if args.rid.startswith("win-") else "pretty"
target = ROOT / "target"
if args.target:
    target /= args.target
source = target / "release" / name
destination = ROOT / "artifacts" / "native" / args.rid / name
destination.parent.mkdir(parents=True, exist_ok=True)
shutil.copy2(source, destination)
