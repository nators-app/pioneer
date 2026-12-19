#!/usr/bin/env bash
set -euo pipefail

WITH_EXTERNAL=0
FORCE_FIRST_PARTY=0
for arg in "$@"; do
  case "$arg" in
    --with-external) WITH_EXTERNAL=1 ;;
    --force) FORCE_FIRST_PARTY=1 ;;
  esac
done

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
TARGET_ROOTS=("$HOME/.gemini/config/skills" "$HOME/.agents/skills")
if [ -d "$HOME/.claude" ]; then
  TARGET_ROOTS+=("$HOME/.claude/skills")
fi

for tr in "${TARGET_ROOTS[@]}"; do
  mkdir -p "$tr"
done

echo "=== [1/3] Installing 1st-Party MIT Skills (Pioneer Suite) ==="
for sdir in "$REPO_ROOT"/skills/*; do
  [ -d "$sdir" ] || continue
  sname="$(basename "$sdir")"
  for tr in "${TARGET_ROOTS[@]}"; do
    dest="$tr/$sname"
    if [ -f "$dest/SKILL.md" ] && [ "$FORCE_FIRST_PARTY" -eq 0 ]; then
      echo "  [SKIP] $sname already present in $tr (pass --force to update)"
    else
      rm -rf "$dest"
      cp -R "$sdir" "$dest"
      echo "  [OK] Installed $sname -> $tr"
    fi
  done
done

echo "=== [2/3] Building & Installing Pure Rust MIT Engines ==="
echo "  [NOTE] 'cartea' is an independent pure-Rust (stdlib only) knowledge-map engine inspired by Graphify (MIT); no Graphify code is included."
if command -v cargo >/dev/null 2>&1; then
  cargo install --path "$REPO_ROOT/scanner" --force
  cargo install --path "$REPO_ROOT/cartea/engine_rust" --force
  cargo install --path "$REPO_ROOT/cartea/standalone_cli" --force
  echo "  [OK] Installed pioneer-sec-audit, cartea, and cartea-standalone"
else
  echo "  [WARN] cargo not found. Install Rust via https://rustup.rs"
fi

if [ "$WITH_EXTERNAL" -eq 1 ]; then
  echo "=== [3/3] Checking 4 External Upstream Skills (Skip if already installed) ==="
  PRIMARY_ROOT="${TARGET_ROOTS[0]}"
  TMP_DIR="$(mktemp -d)"
  trap 'rm -rf "$TMP_DIR"' EXIT

  install_ext() {
    local name="$1" repo="$2" sub="$3" lic="$4"
    if [ -f "$PRIMARY_ROOT/$name/SKILL.md" ]; then
      echo "  [SKIP] External skill '$name' ($lic) is ALREADY installed."
      return 0
    fi
    echo "  [FETCH] Cloning $name ($lic) from $repo ..."
    git clone --depth 1 "$repo" "$TMP_DIR/$name"
    local src="$TMP_DIR/$name/$sub"
    if [ ! -f "$src/SKILL.md" ]; then
      local found
      found="$(find "$TMP_DIR/$name" -name "SKILL.md" | head -n 1 || true)"
      [ -n "$found" ] && src="$(dirname "$found")"
    fi
    if [ -f "$src/SKILL.md" ]; then
      for tr in "${TARGET_ROOTS[@]}"; do
        if [ ! -f "$tr/$name/SKILL.md" ]; then
          mkdir -p "$tr/$name"
          cp -R "$src"/. "$tr/$name"/
          rm -rf "$tr/$name/.git"
          echo "  [OK] Installed external skill '$name' -> $tr"
        fi
      done
    fi
  }

  install_ext "humanizer" "https://github.com/blader/humanizer.git" "." "MIT"
  install_ext "unslop" "https://github.com/heydamir/unslop.git" "." "CC-BY-4.0"
  install_ext "rea-video" "https://github.com/JuneYaooo/rea-video.git" "skills/rea-video" "Apache-2.0"
  install_ext "reverse-engineer-anything" "https://github.com/morluto/rea.git" "skills/reverse-engineer-anything" "MIT"
else
  echo "=== [3/3] External skills skipped (pass --with-external on a new PC) ==="
fi

echo "[DONE] Pioneer Suite setup complete."
