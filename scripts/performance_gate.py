"""Paired CLI check-mode benchmark. Both binaries must process the same files."""
import json
import os
from pathlib import Path
from statistics import median
import subprocess
import sys
import tempfile
import time


def regression(ratios):
    return median(ratios) > 1.20 and sum(r > 1.10 for r in ratios) >= 9


def measure(binary, folder):
    start = time.perf_counter()
    subprocess.run([binary, "--check", folder], check=True,
                   env={**os.environ, "RAYON_NUM_THREADS": "1"})
    return time.perf_counter() - start


def main(base, candidate):
    if not regression([1.4] * 11) or regression([1.0] * 10 + [3.0]):
        raise RuntimeError("threshold self-test failed")
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        for i in range(64):
            fields = "".join(f"    public int Field{j} = {j};\n" for j in range(300))
            (root / f"C{i}.cs").write_text(f"class C{i}\n{{\n{fields}}}\n")
        for binary in (base, candidate):
            measure(binary, root)
        pairs = []
        for i in range(11):
            order = (base, candidate) if i % 2 == 0 else (candidate, base)
            timings = {binary: measure(binary, root) for binary in order}
            pairs.append((timings[base], timings[candidate]))
        ratios = [new / old for old, new in pairs]
        print(json.dumps({"base_candidate_seconds": pairs, "median_ratio": median(ratios)}))
        if regression(ratios):
            raise SystemExit("Sustained CLI slowdown above 20%")


if __name__ == "__main__":
    main(*sys.argv[1:])
