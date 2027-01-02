"""Install only from the built package and exercise the dotnet pretty command."""
import argparse
import json
import os
import platform
from statistics import median
import time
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

    # Compare the same installed executable through each entry point.
    suffix = ".exe" if os.name == "nt" else ""
    arch = {"amd64": "x64", "x86_64": "x64", "arm64": "arm64",
            "aarch64": "arm64"}[platform.machine().lower()]
    system = {"Darwin": "osx", "Windows": "win", "Linux": "linux"}[platform.system()]
    rid = f"{system}-{arch}"
    [native] = tools.glob(f".store/**/native/{rid}/pretty{suffix}")
    shim = tools / f"dotnet-pretty{suffix}"
    commands = {"sdk": ["dotnet", "pretty"], "shim": [str(shim)], "native": [str(native)]}
    samples = {name: [] for name in commands}
    file.write_bytes(formatted)
    expected = None
    for trial in range(12):
        names = list(commands)
        for name in names[trial % 3:] + names[:trial % 3]:
            start = time.perf_counter_ns()
            run = subprocess.run([*commands[name], "--check", str(file)], check=True,
                                 cwd=root, env=env, capture_output=True, timeout=30)
            elapsed = (time.perf_counter_ns() - start) / 1_000_000
            if expected is None:
                expected = (run.stdout, run.stderr)
            if expected != (run.stdout, run.stderr) or file.read_bytes() != formatted:
                raise RuntimeError(f"{name}: check-mode behavior differs")
            if trial:
                samples[name].append(elapsed)

    medians = {name: median(values) for name, values in samples.items()}
    print(json.dumps({"rid": rid, "sha": os.getenv("GITHUB_SHA"),
                      "warm_check_ms": samples, "median_ms": medians,
                      "native_bytes": native.stat().st_size,
                      "package_bytes": sum(p.stat().st_size for p in feed.glob("*.nupkg"))}))
    if summary := os.getenv("GITHUB_STEP_SUMMARY"):
        with open(summary, "a", encoding="utf-8") as stream:
            print(f"### {rid} · warm single-file check (11 samples)", file=stream)
            for name, value in medians.items():
                print(f"- {name}: {value:.2f} ms median", file=stream)
