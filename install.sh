#!/usr/bin/env bash
set -euo pipefail
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

for DEST in "$HOME/.gemini/config/skills" "$HOME/.agents/skills"; do
  mkdir -p "$DEST"
  cp -R "$REPO_ROOT/skills/"* "$DEST/"
  echo "[OK] Installed 10 Pioneer skills into $DEST"
done
