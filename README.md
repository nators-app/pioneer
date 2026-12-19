# Pioneer: Pure Rust 9-Stage Security-First Engineering & Game Architecture Context-Map Suite

**Language**: **English** | [한국어 (Korean)](README.ko.md) | [日本語 (Japanese)](README.ja.md)

[![License: MIT](https://img.shields.io/badge/License-MIT-1E7A56.svg)](LICENSE)
[![Language: Pure Rust](https://img.shields.io/badge/Engine-Pure_Rust_Stdlib-1F1B16.svg)](scanner/Cargo.toml)
[![Context Map: Graphify v0.0.4](https://img.shields.io/badge/Context_Map-gamebook--graphify_v0.0.4-0D9488.svg)](gamebook-graphify/engine_rust/Cargo.toml)

**Pioneer** is a 100% first-party **MIT-licensed** AI agent skill suite and zero-dependency **Pure Rust** toolchain built for **Antigravity (Gemini)**, **Claude Code**, and **OpenAI Codex / GPT**.

It unites two strictly separated workflows through a deterministic **Context Map (`gamebook-graphify`)**:
1. **Knowledge & Dataset Accumulation (`/youtube-book`)**: Reverse-engineers technical lectures into human-readable interactive textbooks while distilling pure quantitative schemas into `gamebook-graphify`.
2. **Production Software & Game Engineering (`/program-maker`)**: Reads **only** the compact `gamebook-graphify` context map (never reading bulky human textbooks, keeping agent context 100% unpolluted), generates a project-specific `PRD / GDD / ASSET / DB` + `OX` foundation checklist, and builds Pure Rust software through **9 adversarial Red-Team security gates**.

---

## 1. Full Skill Tree & License Map

All first-party skills and Pure Rust engines inside this repository are released under the **MIT License**. External upstream skills are kept clean outside this repository to preserve 100% license purity and are automatically fetched (skipping duplicates if already installed) via [`AI_SETUP_GUIDE.md`](AI_SETUP_GUIDE.md) or `install.ps1 -WithExternal` / `./install.sh --with-external`.

```text
[Execution Control]
 ├─ /grill-me   (Pre-execution design interrogation with explicit engineering reasons)
 └─ /goal       (Autonomous execution until compiler, security, and browser QA pass)
      │
      ├──► [Axis A: Knowledge & Textbook Builder] /youtube-book               [1st-Party · MIT]
      │      ├─ Format & Prose Inheritance
      │      │   ├─ /youtube-ui-pro                                           [1st-Party · MIT]
      │      │   ├─ /unslop          (External: github.com/heydamir/unslop)   [Upstream · CC-BY-4.0]
      │      │   └─ /humanizer       (External: github.com/blader/humanizer)  [Upstream · MIT]
      │      ├─ Document Architecture Inheritance
      │      │   └─ /youtube-prd (+ intake / cast-world / story-cut / audit)  [1st-Party · MIT]
      │      ├─ Reverse-Engineering Engines
      │      │   ├─ /reverse-engineer-anything (github.com/morluto/rea)       [Upstream · MIT]
      │      │   ├─ /rea-video       (github.com/JuneYaooo/rea-video)         [Upstream · Apache-2.0]
      │      │   └─ /website-rea-reverse-engineer                             [1st-Party · MIT]
      │      └─ Quantitative Output ──► gamebook-graphify (Pure Rust v0.0.4)  [1st-Party · MIT]
      │
      └──► [Axis B: Pure Rust 9-Stage Security Suite] /program-maker          [1st-Party · MIT]
             ├─ Context Isolation: Reads ONLY gamebook-graphify (ignores human textbooks)
             ├─ Stage 1: /program-1st-personal   (Secrets, .env, .gitignore, anti-bulk-scrape)
             ├─ Stage 2: /program-2nd-database   (Pure Rust DB schema lock & least privilege)
             ├─ Stage 3: /program-3rd-backend    (Pure Rust core/backend, anti-SQLi/IDOR)
             ├─ Stage 4: /program-4th-frontend   (Frontend-backend contract & zero leak)
             ├─ Stage 5: /program-5th-uiux       (Anti-slop UI craft & XSS/CSRF/upload guard)
             ├─ Stage 6: /program-6th-mcp        (Claude/Gemini/GPT CLI & stdio MCP sandbox)
             ├─ Stage 7: /program-7th-security   (Isolated 127.0.0.1 Red-Team penetration tests)
             ├─ Stage 8: /program-8th-github     (Human approval gate & full Git history scan)
             ├─ Stage 9: /program-9th-update     (Deterministic upgrade re-entry routing guide)
             └─ Built-in Pure Rust Scanner: pioneer-sec-audit                 [1st-Party · MIT]
```

---

## 2. Two-Session Context Isolation Architecture

```text
[Session 1: Study & Accumulation] (/youtube-book)
  Video / Reference ──► Human E-Book (HTML/MD for human reading ONLY)
                    └──► Quantitative Schema & Slots ──► [gamebook-graphify]
                                                           (79 Commercial RPG Tables + 25 Slots
                                                            + 0%->100% GUI Studio + Relative CLI/MCP)
                                                                  │
                    (Agent reads ONLY graph.latest.json; human textbooks stay isolated)
                                                                  ▼
[Session 2: Production Game / App Build] (/program-maker + gamebook-graphify)
  1. Query relative context map (e.g. ../catagorism) -> Extract PRD/GDD/ASSET/DB (Sections 1-14)
  2. Enforce Foundation-First OX Lock (Block Layer 4 graphics until Layer 1-2 DB schemas are O)
  3. Build & verify through 9 Pure Rust Red-Team security stages
```

---

## 3. Pure Rust Engines Included (Zero External Crate Dependencies)

1. **`pioneer-sec-audit`** (`scanner/`):
   - Zero-dependency Pure Rust static & `--git-history` secret scanner, OS-username path leak detector, static-hosting bulk-download auditor, and `stdio` MCP server.
2. **`gamebook-graphify` (`v0.0.4`)** (`gamebook-graphify/`):
   - **100% Folder-Name-Agnostic & Relative-Path Native**: Rename `gamebook-graphify` to `../catagorism`, `../atlas`, or anything else. Both the graph directory (`--dir`) and optional separated external data directory (`--source` / `set-source`) resolve purely via relative paths (`graphify.anchor.json`) plus self-contained `./_builtin_sources/`.
   - **GUI Studio (`0% -> 100% -> Completed`)**: Run `gamebook-graphify gui` (or double-click `00_지도구축_스튜디오_실행.cmd` on Windows) to launch a CSRF-protected `127.0.0.1` desktop app window that auto-ingests newly uploaded external files with a live 5-stage percentage progress bar.
3. **`episode-lab-rust` (`v0.0.2`)** (`templates/gamebook_v0_0_02/03_실습코드_및_프롬프트/rust_lab_template/`):
   - Mechanical validator for the 6 Game Planning Agent SPECs (Lead Planner acyclic DAG check, System Planner `TBD` variable stub cross-check, Content quest budget guard, Leveling stage difficulty curve invariants, and Balance seed-fixed `1,000`-iteration battle simulator).

---

## 4. Quickstart & Brand-New PC AI Auto-Setup (Idempotent / Skips Duplicates)

### Option A: One-Sentence Prompt for Any AI Agent on a New PC
Paste this single sentence into Claude Code, Antigravity, or Codex on a new machine:
> `"Clone https://github.com/nators-app/pioneer and follow AI_SETUP_GUIDE.md to install all first-party MIT skills, Pure Rust binaries, and the 4 external upstream skills globally, skipping any skill that is already installed."`

### Option B: Direct Terminal Bootstrap

**Windows (PowerShell)**:
```powershell
git clone https://github.com/nators-app/pioneer.git
cd pioneer
powershell -ExecutionPolicy Bypass -File .\install.ps1 -WithExternal
```

**macOS / Linux (Bash)**:
```bash
git clone https://github.com/nators-app/pioneer.git
cd pioneer
chmod +x install.sh && ./install.sh --with-external
```
*(Without `-WithExternal` / `--with-external`, only first-party MIT skills and Pure Rust binaries in this repo are installed. Existing skills are never duplicated.)*

---

## 5. License & External Upstream Attribution

- **This Repository (All 18 First-Party Skills, `pioneer-sec-audit`, `gamebook-graphify`, and Templates)**: **[MIT License](LICENSE)** (`Copyright (c) 2026 nators-app`).
- **External Upstream Skills (Not bundled in this repo; fetched directly from original authors when `-WithExternal` is used)**:

| Skill Name | Upstream Repository | Author | Upstream License |
| :--- | :--- | :--- | :---: |
| `/reverse-engineer-anything` | https://github.com/morluto/rea | morluto | `MIT` |
| `/humanizer` | https://github.com/blader/humanizer | Siqi Chen | `MIT` |
| `/rea-video` | https://github.com/JuneYaooo/rea-video | JuneYaooo | `Apache-2.0` |
| `/unslop` | https://github.com/heydamir/unslop | Damir Sokolovsky (`@heydamir`) | `CC-BY-4.0` |
