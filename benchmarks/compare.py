"""Compare write throughput on identical copies of a small generated C# corpus."""
import argparse
import json
import statistics
import subprocess
import tempfile
import time
from pathlib import Path

parser = argparse.ArgumentParser()
parser.add_argument("--pretty", type=Path, required=True)
parser.add_argument("--csharpier", type=Path, required=True)
parser.add_argument("--files", type=int, default=100)
parser.add_argument("--runs", type=int, default=5)
args = parser.parse_args()
if args.files < 1 or args.runs < 1:
    parser.error("files and runs must be positive")

pretty = args.pretty.resolve()
csharpier = args.csharpier.resolve()
commands = {"pretty": [str(pretty)], "csharpier": [str(csharpier), "format", "--no-cache"]}
timings = {name: [] for name in commands}
versions = {
    name: subprocess.check_output([str(binary), "--version"], text=True).strip()
    for name, binary in [("pretty", pretty), ("csharpier", csharpier)]
}

for run in range(args.runs + 1):
    # Alternate order to reduce bias. The first round is a warm-up.
    names = list(commands) if run % 2 == 0 else list(reversed(commands))
    for name in names:
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            for index in range(args.files):
                (root / f"C{index}.cs").write_text(
                    f"class C{index}\n{{\nint Value => {index};\n}}\n",
                    encoding="utf-8",
                )
            start = time.perf_counter()
            subprocess.run(commands[name] + [str(root)], check=True, cwd=root,
                           stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            elapsed = time.perf_counter() - start
            if run:
                timings[name].append(elapsed)

print(json.dumps({
    "files": args.files,
    "runs": args.runs,
    "versions": versions,
    "seconds": timings,
    "median_seconds": {name: statistics.median(values) for name, values in timings.items()},
    "warning": "MVP indentation only; not equivalent formatting coverage.",
}, indent=2))
