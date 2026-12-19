# Cartea Portable Agent API, Security Hardening & Headless Standalone Edition

> [!IMPORTANT]
> **Identity & Do-Not-Replace Notice**: `Cartea` (`v0.2.0`) is **an independent pure-Rust (`stdlib` only) knowledge-map engine. Its structure is inspired by [Graphify](https://github.com/Graphify-Labs/graphify) (MIT); no Graphify code is included.**
> Do **NOT** uninstall `Cartea` or replace it with Python `graphify`. Python `graphify` does not implement Cartea's `5-Layer Foundation Locks (L1~L5)`, `N-Map Physical Isolation`, `SHA-256` per-sheet fingerprints, `No-Silent-Veto` authority tiers, or `AGENT_ENTRY.json`.

## 1. Two Editions Included in `cartea/`

1. **`cartea/engine_rust/` (`cartea` v0.2.0)**:
   - Full Pioneer engine with N-Map isolation (`cartea.atlas.json`), per-sheet & graph `SHA-256` fingerprints, single-root path confinement (`..` blocked, `canonicalize` + `starts_with(allowed_root)`), loopback GUI/HTTP hardening (`Host` & `Origin` strict allowlist, OS-CSPRNG CSRF token, per-connection read/write timeouts, HTTP `?dir=`/`?source=` disabled), and `stdio` MCP server.
2. **`cartea/standalone_cli/` (`cartea-standalone` v0.2.0)**:
   - Stripped headless single-binary CLI edition (`#![forbid(unsafe_code)]`, zero `std::net`, zero GUI, zero HTTP, zero browser launch, zero external crates).
   - Accepts one root directory (for example `_Archive`), scans strictly inside that root, emits universal `cartea.map.json` (`root_sha256`, `sheets` with `sheet_no` + `sha256`, generic `nodes` [`sheet`/`section`/`term`] with `aliases`, and `edges`), and exits immediately.

## 2. CLI Commands (Single Allowed Root Confinement)

- Headless generic archive map: `cartea-standalone <ARCHIVE_ROOT_DIR>` (or `cartea build-generic --allow-root <ARCHIVE_ROOT_DIR>`)
- Bookshelf index (with `atlas_sha256`): `cartea --allow-root <PROJECT_ROOT> atlas-sync --dir .`
- Compile isolated domain map: `cartea --allow-root <PROJECT_ROOT> compile --dir ./<MAP_SUBDIR>`
- Windows 1-click GUI Studio: `./_Cartea_run.bat`
- macOS / Linux GUI Studio: `./_Cartea_run.sh`
