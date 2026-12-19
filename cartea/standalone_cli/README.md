# Cartea Standalone Headless CLI (`cartea-standalone`)

Headless, zero-network, zero-GUI, single-binary edition of **Cartea** (an independent pure-Rust `stdlib`-only knowledge-map engine; structure inspired by [Graphify](https://github.com/Graphify-Labs/graphify) under MIT; includes no Graphify code).

## Design Contract (Isolated Archive / Workshop Integration)

1. **CLI-Only Batch Execution**: Takes one root directory (for example `_Archive`), generates `cartea.map.json` inside that root, prints a 1-line JSON summary, and exits (`0`). No GUI, no HTTP server, no browser launch.
2. **Single-Root Confinement**: Every traversed directory, file, and `--out` target is checked with `fs::canonicalize` + `starts_with(&canon_root)`. Symlinks or `..` segments leaving the given root are blocked.
3. **Zero Network & Zero External Dependencies**: `#![forbid(unsafe_code)]`, `[dependencies]` empty, `std::net` unused, compiles into a single self-contained `.exe`.
4. **Universal Map Schema (`cartea-generic-map-v1`)**:
   - `root_sha256`: 64-hex FIPS 180-4 SHA-256 over all sorted `(rel_path, sheet_sha256)` pairs.
   - `sheets[]`: `sheet_no` (`1..N`), `sheet_id` (`SH-0001`..), `rel_path`, `bytes`, `sha256`, `change` (`added` / `modified` / `unchanged`).
   - `nodes[]`: Generic kinds only (`sheet`, `section`, `term`) with `sha256`, `aliases[]` (keyword alias candidates), and `keywords[]`. Contains zero Pioneer-specific node types.
   - `edges[]`: `CONTAINS_SECTION`, `MENTIONS_TERM`, `REFERENCES_SHEET`, `CO_OCCURS`.

## Build & Run

```powershell
cargo build --release --manifest-path .\Cargo.toml
.\target\release\cartea-standalone.exe <PATH_TO_ARCHIVE_ROOT>
```
