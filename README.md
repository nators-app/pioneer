# Pioneer: Pure Rust 9-Stage Security Engineering & Cartea N-Map Context Suite

**Languages**: **English** | [한국어](README.ko.md) | [日本語](README.ja.md)

[![License: MIT](https://img.shields.io/badge/License-MIT-1E7A56.svg)](LICENSE)
[![Language: Pure Rust](https://img.shields.io/badge/Engine-Pure_Rust_Stdlib-1F1B16.svg)](scanner/Cargo.toml)
[![Context Map: Cartea v0.1.0](https://img.shields.io/badge/Context_Map-Cartea_v0.1.0_(Rust_Fork_of_Graphify)-0D9488.svg)](cartea/engine_rust/Cargo.toml)

**Pioneer** is a **100% first-party MIT-licensed** global agent skill suite and zero-dependency (`stdlib`-only) **Pure Rust** toolchain working across **Antigravity (Gemini)**, **Claude Code**, and **OpenAI Codex / GPT**.

> [!IMPORTANT]
> **What is `Cartea`? (Do NOT Replace with Python `graphify`)**
> `Cartea` (`cartea/`, `/Cartea`, `/youtube-book-Cartea`) is Pioneer's **Pure Rust (`stdlib`, zero external crates) rebuilt fork of the MIT `Graphify` knowledge-graph architecture**, purpose-built with **5-Layer Foundation Locks (`L1~L5`)**, **Multi-Layer N-Map Physical Isolation (`cartea.atlas.json`)**, **`No Silent Veto` 3-tier authority tags**, and Pure ASCII cross-platform GUI Studio launchers (`_Cartea_run.bat` / `_Cartea_run.sh`).
> It uses the distinct name **`Cartea`** so it never collides with existing Python `graphify` installations. **Do NOT delete `Cartea` or replace it with upstream Python `graphify`**, or `/program-maker` and `/youtube-book` context gates will not work.

---

## 1. Full Skill Tree & License Architecture (22 First-Party MIT Skills + 4 External Upstreams)

```text
[Top-Level Execution Control]
 ├─ /grill-me   (Pre-execution flaw diagnosis · numbered options with explicit recommendation reasons)
 └─ /goal       (Autonomous completion through compilation, security audit, and browser verification)
      │
      ├──► [Axis A: Textbook Authoring & Batch N-Map Builder]
      │      ├─ /youtube-book                 (1 video -> Interactive Dual-Switch HTML Textbook + 4 Docs) [1st-Party · MIT]
      │      ├─ /youtube-book-Cartea          (Standalone batch backfill of un-synced analyses -> Cartea) [1st-Party · MIT]
      │      ├─ /Cartea                       (Pure Rust N-Map physically isolated context engine)        [1st-Party · MIT]
      │      ├─ Visual & Prose Formatting
      │      │   ├─ /youtube-ui-pro                                                                       [1st-Party · MIT]
      │      │   ├─ /unslop                   (Upstream: github.com/heydamir/unslop)                      [External · CC-BY-4.0]
      │      │   └─ /humanizer                (Upstream: github.com/blader/humanizer)                     [External · MIT]
      │      ├─ 1-Command YouTube Parent Hub Router
      │      │   └─ /youtube-prd              (Auto-routes natural text or asks via /grill-me 1 / 2 / 3)  [1st-Party · MIT]
      │      │       ├─ [1] Single 16:9 Video (+ intake / cast-world / story-cut / global-audit)          [1st-Party · MIT]
      │      │       ├─ [2] /youtube-prd-channel   (4-country channel forensic benchmark & 100-OX PRD)    [1st-Party · MIT]
      │      │       └─ [3] /youtube-prd-checklist (6-Senses & Universal 8-Judge 40-OX fun evaluation)    [1st-Party · MIT]
      │      └─ Reverse-Engineering Engines
      │          ├─ /reverse-engineer-anything (Upstream: github.com/morluto/rea)                         [External · MIT]
      │          ├─ /rea-video                 (Upstream: github.com/JuneYaooo/rea-video)                 [External · Apache-2.0]
      │          └─ /website-rea-reverse-engineer                                                         [1st-Party · MIT]
      │
      └──► [Axis B: Pure Rust 9-Stage Security-First Engineering] /program-maker                          [1st-Party · MIT]
             ├─ Two-Session & N-Map Isolation: Reads ONLY Cartea `role=blueprint` map (never human textbooks or experimental judge maps)
             ├─ Stage 1~9: /program-1st-personal .. /program-9th-update                                   [1st-Party · MIT]
             └─ Bundled Pure Rust Security Scanner: pioneer-sec-audit                                     [1st-Party · MIT]
```

---

## 2. Multi-Layer N-Map Physical Isolation & `No Silent Veto` (`Cartea`)

1. **N Physically Isolated Cartridge Maps (`cartea.atlas.json` + `cartea.anchor.json`)**:
   - Instead of dumping engineering DB rules, experimental game-fun jury rubrics, YouTube pitch rhetoric, algorithm discovery, and GEO marketing into one polluted graph, `Cartea` isolates each scope in its own physical folder (`role: blueprint`, `judge_lab`, `yt_pitch_context`, `yt_algo_discovery`, `geo_marketing`, ... `map-N`) while keeping a lightweight bookshelf index (`cartea.atlas.json`) on top.
2. **Traffic-Light Authority Tiers & `No Silent Veto`**:
   - Every node is tagged `LOCKED_SPEC`, `OBSERVATION`, or `EXPERIMENTAL`.
   - **`NO_SILENT_VETO` Rule**: Agents are strictly forbidden from silently censoring or dropping a feature when an `OBSERVATION` or `EXPERIMENTAL` node conflicts with another rule. Agents must ask the user via `/grill-me` in plain, middle-school-clear language explaining both why to keep/adapt and why to exclude.
3. **Pure ASCII Global Launchers**:
   - Double-click `_Cartea_run.bat` (Windows) or run `./_Cartea_run.sh` (macOS/Linux) for the frameless `0% -> 100%` live build GUI Studio with zero non-ASCII codepage issues worldwide.

---

## 3. One-Prompt New-PC Setup (Idempotent, Zero Duplicate Installs)

Tell Claude Code, Antigravity, or Codex on any new computer:
> `"Clone https://github.com/nators-app/pioneer and follow AI_SETUP_GUIDE.md to install the 22 first-party MIT skills, Pure Rust binaries (pioneer-sec-audit & cartea), and 4 external skills (skip any external skill already installed)."`

Or run directly:
```powershell
# Windows PowerShell
git clone https://github.com/nators-app/pioneer.git
cd pioneer
powershell -ExecutionPolicy Bypass -File .\install.ps1 -WithExternal
```
```bash
# macOS / Linux
git clone https://github.com/nators-app/pioneer.git
cd pioneer
chmod +x install.sh && ./install.sh --with-external
```

---

## 4. License & Upstream Attribution

- **All repository code, 3 Pure Rust crates (`pioneer-sec-audit`, `cartea`, `episode-lab-rust`), and 22 first-party skills**: **[MIT License](LICENSE)** (`Copyright (c) 2026 nators-app`). `Cartea` is a clean-room Pure Rust (`stdlib`) rebuilt fork inspired by MIT `Graphify`.
- **4 External Upstream Skills (excluded from repo source tree; auto-fetched idempotently via `-WithExternal`)**:
  - `/reverse-engineer-anything`: https://github.com/morluto/rea (`MIT`)
  - `/humanizer`: https://github.com/blader/humanizer (`MIT`, Siqi Chen)
  - `/rea-video`: https://github.com/JuneYaooo/rea-video (`Apache-2.0`, JuneYaooo)
  - `/unslop`: https://github.com/heydamir/unslop (`CC-BY-4.0`, Damir Sokolovsky `@heydamir`)
