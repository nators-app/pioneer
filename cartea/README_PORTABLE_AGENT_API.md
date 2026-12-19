# Cartea Portable Agent API & N-Map Physical Isolation Guide

> [!IMPORTANT]
> **Identity & Do-Not-Replace Notice**: `Cartea` (`v0.1.0`) is Pioneer's **Pure Rust (`stdlib`, zero-dependency) rebuilt fork of the MIT `Graphify` knowledge-graph architecture**.
> Do **NOT** uninstall `Cartea` or replace it with upstream Python `graphify` (`pip install graphify`). Upstream `graphify` does not implement Cartea's `5-Layer Foundation Locks (L1~L5)`, `N-Map Physical Isolation`, `No-Silent-Veto` authority tiers, `AGENT_ENTRY.json`, or the `_Cartea_run.bat` local GUI Studio required by `/program-maker` and `/youtube-book`.

## 1. Multi-Layer N-Map Physical Isolation (`cartea.atlas.json` + `cartea.anchor.json`)

Cartea separates different research and engineering scopes into **N physically isolated cartridge maps** so experimental evaluation rules or marketing research never pollute the core engineering blueprint:

1. **Map #1 (`role: blueprint`)**: Pure engineering schemas, commercial DB tables, and `/youtube-book` verified system lectures -> read by `/program-maker` during game construction.
2. **Map #2 (`role: judge_lab`)**: Game fun evaluation rubrics (`8 Judges` / `6 Senses`) and Steam trend ledgers -> isolated in its own directory for pre-production topic evaluation.
3. **Map #3..#N (`role: yt_pitch_context`, `yt_algo_discovery`, `geo_marketing`, `custom`)**: Expandable isolated maps registered in top-level `cartea.atlas.json`.

## 2. Traffic-Light Authority Tiers & `No Silent Veto` Constitution

Every node carries one of three tiers:
- `LOCKED_SPEC`: Confirmed engineering schema or locked slot.
- `OBSERVATION`: Lecture or external case note (not 100% absolute truth).
- `EXPERIMENTAL`: Experimental rubric or hypothesis under test.

**Mandatory Agent Rule (`NO_SILENT_VETO`)**: When an `OBSERVATION` or `EXPERIMENTAL` node conflicts with another rule or user intent, AI agents are strictly forbidden from silently dropping or hiding the idea. Agents must ask the author via `/grill-me` in plain, middle-school-clear language explaining both (1) the reason to include/adapt and (2) the reason to exclude.

## 3. Pure ASCII Global CLI & GUI Launchers

- Windows 1-click GUI Studio: `./_Cartea_run.bat`
- macOS / Linux GUI Studio: `./_Cartea_run.sh`
- CLI commands (100% relative paths, folder-rename safe, legacy `graphify.anchor.json` compatible):
  - `cartea atlas-list --dir ..`
  - `cartea init-map --dir ../map_03_pitch --id map-03-yt-pitch --role yt_pitch_context --title "YouTube Pitch Context Map" --source ../pitch_notes`
  - `cartea compile --dir ../<ANY_RENAMED_MAP_DIR>`
  - `cartea query-node ITEM_DATA --dir ../<ANY_RENAMED_MAP_DIR>`
  - `cartea check-gate 4 --dir ../<ANY_RENAMED_MAP_DIR>`
  - `cartea mcp`
