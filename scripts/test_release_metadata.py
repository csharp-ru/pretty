"""Test version agreement and fail-closed package verification without NuGet."""
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from zipfile import ZipFile

from release_metadata import PACKAGE, ROOT, package_version

VERIFY = ROOT / "scripts/verify-package.py"
RIDS = ("linux-x64", "linux-arm64", "osx-x64", "osx-arm64", "win-x64", "win-arm64")


class ReleaseTests(unittest.TestCase):
    def test_versions_agree(self):
        self.assertTrue(package_version())

    def test_rejects_version_mismatch(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "Cargo.toml").write_text(
                '[workspace.package]\nversion = "1.0.0"\n', encoding="utf-8"
            )
            project = root / "dotnet/Pretty.Tool/Pretty.Tool.csproj"
            project.parent.mkdir(parents=True)
            project.write_text(
                f"<Project><PropertyGroup><PackageId>{PACKAGE}</PackageId>"
                "<Version>2.0.0</Version></PropertyGroup></Project>",
                encoding="utf-8",
            )
            with self.assertRaises(ValueError):
                package_version(root)

    def check_package(self, *, missing=None, package_id=PACKAGE, expected=0):
        version = package_version()
        with tempfile.TemporaryDirectory() as directory:
            package = Path(directory) / f"{PACKAGE}.{version}.nupkg"
            with ZipFile(package, "w") as archive:
                archive.writestr(
                    f"{PACKAGE}.nuspec",
                    f'<package xmlns="http://schemas.microsoft.com/packaging/2013/05/nuspec.xsd">'
                    f"<metadata><id>{package_id}</id><version>{version}</version></metadata></package>",
                )
                for rid in RIDS:
                    if rid == missing:
                        continue
                    name = "pretty.exe" if rid.startswith("win-") else "pretty"
                    archive.writestr(f"tools/net10.0/any/native/{rid}/{name}", b"fixture")
            result = subprocess.run(
                [sys.executable, str(VERIFY), str(package)],
                capture_output=True, text=True,
            )
            self.assertEqual(result.returncode, expected, result.stderr)

    def test_complete_package(self):
        self.check_package()

    def test_rejects_missing_target(self):
        self.check_package(missing="osx-arm64", expected=1)

    def test_rejects_wrong_identity(self):
        self.check_package(package_id="not-pretty", expected=1)


if __name__ == "__main__":
    unittest.main()
