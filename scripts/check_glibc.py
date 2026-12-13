"""Verify the glibc requirements of a Linux release binary."""

import re
import subprocess
import sys


def check_versions(output: str) -> tuple[int, ...]:
    versions = re.findall(r"\bGLIBC_(\d+(?:\.\d+)+)\b", output)
    if not versions:
        raise ValueError("No glibc version requirements found")
    highest = max(tuple(map(int, version.split("."))) for version in versions)
    if highest > (2, 35):
        raise ValueError(f"Requires glibc {'.'.join(map(str, highest))}, exceeding 2.35")
    return highest


if __name__ == "__main__":
    info = subprocess.check_output(
        ["readelf", "--version-info", "--wide", sys.argv[1]], text=True
    )
    print("Maximum required glibc version", ".".join(map(str, check_versions(info))))
