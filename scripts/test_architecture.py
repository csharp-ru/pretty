"""Regression tests for the architecture gate."""
import tempfile
import unittest
from pathlib import Path

import check_architecture as architecture


def metadata(core_deps=(), cli_deps=("pretty-core",), extra=()):
    packages = [
        {"id": name, "name": name, "dependencies": [
            {"name": dep, "path": "/local" if dep == "pretty-core" else None}
            for dep in deps
        ]}
        for name, deps in [("pretty-core", core_deps), ("pretty-cli", cli_deps)]
    ]
    packages.extend(extra)
    return {"packages": packages, "workspace_members": [p["id"] for p in packages]}


class ArchitectureTests(unittest.TestCase):
    def test_current_boundaries(self):
        self.assertEqual(architecture.violations(metadata(
            ("tree-sitter", "tree-sitter-c-sharp"), ("pretty-core", "rayon")
        )), [])

    def test_rejects_cli_dependency_in_core(self):
        self.assertIn("pretty-core: forbidden dependency pretty-cli",
                      architecture.violations(metadata(("pretty-cli",))))

    def test_rejects_unreviewed_dependency(self):
        self.assertIn("pretty-core: forbidden dependency tokio",
                      architecture.violations(metadata(("tokio",))))

    def test_rejects_unknown_crate(self):
        self.assertTrue(architecture.violations(metadata(
            extra=({"id": "unexpected", "name": "unexpected", "dependencies": []},)
        )))

    def test_rejects_registry_core(self):
        data = metadata()
        data["packages"][1]["dependencies"][0]["path"] = None
        self.assertIn("pretty-cli: pretty-core must be a local workspace dependency",
                      architecture.violations(data))

    def test_rejects_weakened_lint_or_missing_inheritance(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "Cargo.toml").write_text(
                '[workspace.lints.rust]\nunsafe_code = "allow"\n',
                encoding="utf-8",
            )
            crate = root / "core.toml"
            crate.write_text('[lints.rust]\nunsafe_code = "allow"\n', encoding="utf-8")
            data = {
                "workspace_members": ["core"],
                "packages": [{"id": "core", "name": "pretty-core", "manifest_path": str(crate)}],
            }
            errors = architecture.lint_violations(data, root)
            self.assertIn("Required workspace lint rust.unsafe_code = forbid", errors)
            self.assertIn("pretty-core: must inherit workspace lints", errors)



if __name__ == "__main__":
    unittest.main()
