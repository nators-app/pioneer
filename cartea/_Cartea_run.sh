#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if command -v cartea >/dev/null 2>&1; then
  exec cartea gui --dir .
elif [ -f "./engine_rust/Cargo.toml" ]; then
  exec cargo run --release --manifest-path ./engine_rust/Cargo.toml -- gui --dir .
else
  echo "Open ./index.latest.html in your browser."
fi
