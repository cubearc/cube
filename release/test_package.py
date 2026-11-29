"""Exercise distribution staging, manifests and consumer metadata."""

import contextlib
import io
import os
import subprocess
import tarfile
import tempfile
import unittest
import zipfile
from pathlib import Path
from unittest.mock import patch

import package


class DistributionTests(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.root = Path(scratch.name)
        self.binary = self.root / "binary"
        self.binary.write_bytes(b"fixture executable")
        self.version = "0.18.0"

    def test_version_must_match_the_cli_package(self):
        with patch.object(package, "cli_version", return_value=self.version):
            self.assertEqual(package.checked_version("v0.18.0"), self.version)
            for tag in ("v0.18.1", "0.18.0", "v0.18.0/other"):
                with self.subTest(tag=tag), self.assertRaises(ValueError):
                    package.checked_version(tag)

    def test_archives_stage_the_same_notice_files_beside_the_binary(self):
        archives = {}
        for target in package.TARGETS:
            archive = package.make_archive(target, self.version, self.binary, self.root)
            archives[target] = archive.name
            if target.endswith("msvc"):
                with zipfile.ZipFile(archive) as bundle:
                    self.assertEqual(
                        set(bundle.namelist()),
                        {"cube.exe", "LICENSE", "THIRD_PARTY_NOTICES"},
                    )
                    self.assertEqual(bundle.read("cube.exe"), self.binary.read_bytes())
            else:
                with tarfile.open(archive) as bundle:
                    self.assertEqual(
                        set(bundle.getnames()),
                        {"cube", "LICENSE", "THIRD_PARTY_NOTICES"},
                    )
                    self.assertEqual(bundle.getmember("cube").mode, 0o755)
                    self.assertEqual(
                        bundle.extractfile("cube").read(), self.binary.read_bytes()
                    )
        self.assertEqual(
            archives["x86_64-unknown-linux-gnu"],
            "cube-0.18.0-x86_64-unknown-linux-gnu.tar.gz",
        )

    @unittest.skipUnless(os.name == "nt", "requires Windows PowerShell host")
    def test_windows_lifecycle_script_parses_before_build(self):
        script = Path(__file__).with_name("windows.ps1").resolve()
        parser = (
            "[System.Management.Automation.Language.Parser]::ParseFile("
            "$env:CUBE_LIFECYCLE_TEST, [ref]$tokens, [ref]$parseErrors) | Out-Null; "
            "if ($parseErrors) { $parseErrors | Out-String | Write-Error; exit 1 }"
        )
        subprocess.run(
            [
                "pwsh",
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "$tokens = $null; $parseErrors = $null; " + parser,
            ],
            env={**os.environ, "CUBE_LIFECYCLE_TEST": str(script)},
            check=True,
        )

    def test_manifest_rejects_missing_changed_and_unexpected_files(self):
        for name in package.asset_names(self.version):
            (self.root / name).write_text(name)
        package.write_checksums(self.root, self.version)
        valid = package.verify_checksums(self.root, self.version)
        self.assertEqual(set(valid), set(package.asset_names(self.version)))
        self.assertEqual(len(valid), 6)
        target = self.root / next(iter(valid))
        target.unlink()
        with self.assertRaises(FileNotFoundError):
            package.verify_checksums(self.root, self.version)
        target.write_text("corrupt")
        with self.assertRaises(ValueError):
            package.verify_checksums(self.root, self.version)
        target.write_text(target.name)
        manifest = self.root / "SHA256SUMS"
        manifest.write_text(manifest.read_text() + "0" * 64 + "  ../unreviewed\n")
        with self.assertRaises(ValueError):
            package.verify_checksums(self.root, self.version)

    def test_formula_is_derived_from_the_verified_release(self):
        for name in package.asset_names(self.version):
            (self.root / name).write_text(name)
        package.write_checksums(self.root, self.version)
        expected = package.verify_checksums(self.root, self.version)
        with contextlib.redirect_stdout(io.StringIO()) as output:
            package.print_formula(self.root, self.version)
        formula = output.getvalue()
        for target in package.TARGETS:
            name = package.archive_name(target, self.version)
            if target.endswith("msvc"):
                self.assertNotIn(name, formula)
            else:
                self.assertIn(f"/releases/download/v{self.version}/{name}", formula)
                self.assertIn(f'sha256 "{expected[name]}"', formula)
        self.assertIn("bin.install", formula)


if __name__ == "__main__":
    unittest.main()
