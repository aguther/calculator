"""Generate WinGet manifests from the actual Inno Setup binary."""

import hashlib
from pathlib import Path
import tomllib

ROOT = Path(__file__).resolve().parents[1]
PACKAGE = "AGuther.Calculator"
PRODUCT_CODE = "{ACD74393-EE88-4BCE-B749-53AC72E8AC83}_is1"
URL = "https://github.com/aguther/calculator"


def generate(root, version):
    installer = root / "release" / f"calculator-{version}-windows-x64-setup.exe"
    digest = hashlib.sha256(installer.read_bytes()).hexdigest().upper()
    directory = root / ".cache/manifests/a/AGuther/Calculator" / version
    directory.mkdir(parents=True, exist_ok=True)

    def write(kind, suffix, fields):
        schema = f"https://aka.ms/winget-manifest.{kind}.1.10.0.schema.json"
        (directory / f"{PACKAGE}{suffix}.yaml").write_text(
            f"# yaml-language-server: $schema={schema}\n\n"
            f"PackageIdentifier: {PACKAGE}\nPackageVersion: {version}\n"
            f"{fields}\nManifestType: {kind}\nManifestVersion: 1.10.0\n",
            encoding="utf-8",
        )

    write("version", "", "DefaultLocale: en-US")
    write("defaultLocale", ".locale.en-US", f"""PackageLocale: en-US
Publisher: Andreas Guther
PublisherUrl: https://github.com/aguther
PublisherSupportUrl: {URL}/issues
PackageName: Calculator
PackageUrl: {URL}
License: MIT
LicenseUrl: {URL}/blob/v{version}/LICENSE
ShortDescription: Calculate times and numbers with a reviewable calculation history.
ReleaseNotesUrl: {URL}/releases/tag/v{version}""")
    write("installer", ".installer", f"""InstallerType: inno
UpgradeBehavior: install
ProductCode: '{PRODUCT_CODE}'
AppsAndFeaturesEntries:
  - DisplayName: Calculator {version}
    ProductCode: '{PRODUCT_CODE}'
Installers:
  - Architecture: x64
    Scope: user
    InstallerSwitches:
      Custom: /CURRENTUSER
    InstallerUrl: {URL}/releases/download/v{version}/{installer.name}
    InstallerSha256: {digest}
  - Architecture: x64
    Scope: machine
    InstallerSwitches:
      Custom: /ALLUSERS
    InstallerUrl: {URL}/releases/download/v{version}/{installer.name}
    InstallerSha256: {digest}""")
    return directory


if __name__ == "__main__":
    workspace = tomllib.loads((ROOT / "Cargo.toml").read_text())["workspace"]
    print(generate(ROOT, workspace["package"]["version"]))
