"""Enforce direct dependency boundaries from Cargo's own metadata."""
import json
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ALLOWED = {
    "pretty-core": {"tree-sitter", "tree-sitter-c-sharp"},
    "pretty-cli": {"pretty-core", "clap", "ignore", "rayon", "tempfile"},
}
REQUIRED_LINTS = {
    "rust": {"unsafe_code": "forbid"},
    "clippy": {
        name: "deny"
        for name in ("unwrap_used", "expect_used", "panic", "todo", "unimplemented", "dbg_macro")
    },
}


def violations(metadata):
    errors = []
    members = set(metadata["workspace_members"])
    packages = [p for p in metadata["packages"] if p["id"] in members]
    names = {p["name"] for p in packages}
    if names != set(ALLOWED):
        errors.append(f"Unexpected workspace members: {sorted(names ^ set(ALLOWED))}")
    for package in packages:
        name = package["name"]
        for dep in package["dependencies"]:
            target = dep["name"]
            if target not in ALLOWED.get(name, set()):
                errors.append(f"{name}: forbidden dependency {target}")
            if target in ALLOWED and not dep.get("path"):
                errors.append(f"{name}: {target} must be a local workspace dependency")
    return errors


def lint_violations(metadata, root):
    errors = []
    with (root / "Cargo.toml").open("rb") as file:
        lints = tomllib.load(file)["workspace"].get("lints", {})
    for group, rules in REQUIRED_LINTS.items():
        for name, severity in rules.items():
            if lints.get(group, {}).get(name) != severity:
                errors.append(f"Required workspace lint {group}.{name} = {severity}")
    members = set(metadata["workspace_members"])
    for package in metadata["packages"]:
        if package["id"] not in members:
            continue
        with Path(package["manifest_path"]).open("rb") as file:
            if tomllib.load(file).get("lints") != {"workspace": True}:
                errors.append(f"{package['name']}: must inherit workspace lints")
    return errors


def main():
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--no-deps", "--format-version", "1"],
        cwd=ROOT,
        text=True,
    ))
    errors = violations(metadata) + lint_violations(metadata, ROOT)
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print("Architecture and workspace lint policy passed.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
