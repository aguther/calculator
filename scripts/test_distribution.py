"""Exercise release inputs without a signing key, network or platform tools."""

import hashlib
import json
from pathlib import Path
import tempfile
import unittest

from checksums import checksums
from winget import generate, PACKAGE, ROOT


class DistributionTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.release = self.root / "release"
        self.release.mkdir()
        self.version = "1.20.3"
        self.setup = self.release / "calculator-1.20.3-windows-x64-setup.exe"
        self.setup.write_bytes(b"test installer")

    def test_installer_matches_inno_registration(self):
        folder = generate(self.root, self.version)
        installer = (folder / f"{PACKAGE}.installer.yaml").read_text()
        script = (ROOT / "packaging/windows/calculator.iss").read_text()
        app_id = script.split("AppId={")[1].splitlines()[0]
        self.assertIn(
            f"ProductCode: '{app_id}_is1'\n"
            "AppsAndFeaturesEntries:\n"
            f"  - DisplayName: Calculator {self.version}\n"
            f"    ProductCode: '{app_id}_is1'\nInstallers:",
            installer,
        )
        self.assertIn(f"/v{self.version}/{self.setup.name}", installer)
        digest = hashlib.sha256(self.setup.read_bytes()).hexdigest().upper()
        self.assertEqual(installer.count(f"InstallerSha256: {digest}"), 2)
        for scope, switch in [("user", "CURRENTUSER"), ("machine", "ALLUSERS")]:
            self.assertIn(f"Scope: {scope}\n    InstallerSwitches:\n      Custom: /{switch}", installer)
        self.assertEqual(len(list(folder.glob("*.yaml"))), 3)

    def test_release_requires_all_assets_and_rejects_stale_files(self):
        with self.assertRaises(SystemExit):
            checksums(self.release, self.version)
        app = "io.github.aguther.calculator"
        template = (ROOT / f"packaging/flatpak/{app}.json.in").read_text()
        manifest = json.loads(template.replace("@VERSION@", self.version))
        source = manifest["modules"][0]["sources"][0]
        archive = source["url"].split("/")[-1]
        checker = source["x-checker-data"]["asset-name"]
        self.assertEqual(archive, checker.replace("$version", self.version))
        for name in [
            archive, f"{app}.json", "calculator.png", "calculator-1.20.3-windows-x64.zip",
            "calculator-1.20.3-linux-x64.tar.gz", "calculator-1.20.3-linux-x64.flatpak",
        ]:
            (self.release / name).write_bytes(b"fixture")
        checksums(self.release, self.version)
        checksums(self.release, self.version)
        lines = (self.release / "SHA256SUMS.txt").read_text().splitlines()
        self.assertEqual(len(lines), 7)
        (self.release / "stale.exe").touch()
        with self.assertRaises(SystemExit):
            checksums(self.release, self.version)
