"""Require the complete desktop release and hash every published asset."""

import hashlib
from pathlib import Path
import tomllib

ROOT = Path(__file__).resolve().parents[1]


def checksums(directory, version):
    prefix = f"calculator-{version}"
    expected = {
        f"{prefix}-windows-x64.zip",
        f"{prefix}-windows-x64-setup.exe",
        f"{prefix}-linux-x64.tar.gz",
        f"{prefix}-linux-x64.flatpak",
        f"{prefix}-source.tar.gz",
        "io.github.aguther.calculator.json",
        "calculator.png",
    }
    actual = {file.name for file in directory.iterdir()} - {"SHA256SUMS.txt"}
    if actual != expected:
        raise SystemExit(f"Unexpected or missing release files: {actual ^ expected}")
    lines = []
    for name in sorted(expected):
        with (directory / name).open("rb") as file:
            digest = hashlib.file_digest(file, "sha256").hexdigest()
        lines.append(f"{digest}  {name}\n")
    (directory / "SHA256SUMS.txt").write_text("".join(lines), newline="\n")


if __name__ == "__main__":
    workspace = tomllib.loads((ROOT / "Cargo.toml").read_text())["workspace"]
    checksums(ROOT / "release", workspace["package"]["version"])
