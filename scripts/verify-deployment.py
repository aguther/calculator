"""Confirm that a deployment serves the exact web build verified by CI."""

import json
import pathlib
import sys
import time
import urllib.error
import urllib.request


def verify(base_url, expected_build, attempts=12, delay=5, *, assets=()):
    """Retry until the deployment serves the expected content-derived build ID."""
    last_error = "No response"
    for attempt in range(attempts):
        try:
            path = "/build-info.json"
            request = urllib.request.Request(
                base_url.rstrip("/") + path,
                headers={
                    "Cache-Control": "no-cache",
                    "User-Agent": "calculator-deployment-check/1.0",
                },
            )
            with urllib.request.urlopen(request, timeout=10) as response:
                actual = json.loads(response.read(1024 * 1024))["build"]
            if actual == expected_build:
                # A matching build ID alone does not guarantee cache.addAll succeeds.
                for path in assets:
                    asset = urllib.request.Request(
                        base_url.rstrip("/") + path, headers=request.headers
                    )
                    with urllib.request.urlopen(asset, timeout=15) as response:
                        while response.read(65536):
                            pass
                print("Verified deployed build:", actual, "assets:", len(assets))
                return
            last_error = (
                "Expected build " + expected_build + ", received " + str(actual)
            )
        except (OSError, ValueError, KeyError, TypeError) as error:
            last_error = f"{path}: {error}"
        if attempt + 1 < attempts:
            time.sleep(delay)
    raise SystemExit("Deployment verification failed: " + last_error)


if __name__ == "__main__":
    expected = json.loads(pathlib.Path(sys.argv[2]).read_text(encoding="utf-8"))
    verify(sys.argv[1], expected["build"], assets=["/sw.js", *expected["assets"]])
