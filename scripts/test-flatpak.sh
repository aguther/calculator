#!/usr/bin/env bash
# Run only in CI inside a fresh Xvfb session with synthetic input.
set -euo pipefail
app=io.github.aguther.calculator
flatpak run --env=LIBGL_ALWAYS_SOFTWARE=1 "$app" &
pid=$!
trap 'flatpak kill "$app" || true' EXIT
window=$(timeout 45 xdotool search --sync --onlyvisible --name Calculator | head -1)
xdotool windowfocus "$window"
xdotool key 1 4 5 plus 3 0 Return
sleep 1
kill -0 "$pid"
import -window "$window" release/calculator.png
