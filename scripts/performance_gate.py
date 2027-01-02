"""Paired CLI check-mode benchmark. Both binaries must process the same files."""
import json
import os
import platform
from math import ceil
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


def stats(samples):
    return {"p50": median(samples), "p95": sorted(samples)[ceil(.95 * len(samples)) - 1]}


def report(pairs):
    ratios = [new / old for old, new in pairs]
    base, candidate = zip(*pairs)
    return {
        "schema": 1,
        "scenario": "native-check-clean-v1",
        "files": 64, "fields_per_file": 300, "threads": 1,
        "platform": platform.platform(),
        "sha": os.getenv("GITHUB_SHA"), "base_sha": os.getenv("BASE_SHA"),
        "head_sha": os.getenv("HEAD_SHA"), "run_id": os.getenv("GITHUB_RUN_ID"),
        "base_candidate_seconds": pairs,
        "base_seconds": stats(base), "candidate_seconds": stats(candidate),
        "median_ratio": median(ratios),
        "threshold": "median > 1.20 and at least 9 ratios > 1.10",
        "result": "fail" if regression(ratios) else "pass",
    }


def publish(pairs, output):
    data = report(pairs)
    payload = json.dumps(data, indent=2)
    print(payload)
    if output:
        Path(output).write_text(payload + "\n", encoding="utf-8")
    if summary := os.getenv("GITHUB_STEP_SUMMARY"):
        with open(summary, "a", encoding="utf-8") as stream:
            print("### Native CLI check · 64 synthetic files · 11 pairs", file=stream)
            print("| ms | p50 | p95 |\n|---|---:|---:|", file=stream)
            for name in ("base", "candidate"):
                times = data[name + "_seconds"]
                print(f"| {name} | {1000*times['p50']:.2f} | {1000*times['p95']:.2f} |", file=stream)
            print(f"\nMedian ratio {data['median_ratio']:.3f} · **{data['result']}**", file=stream)
    if data["result"] == "fail":
        raise SystemExit("Sustained CLI slowdown above 20%")


def main(base, candidate, output=None):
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
        publish(pairs, output)


if __name__ == "__main__":
    main(*sys.argv[1:])
