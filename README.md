# Pioneer: Rust 9-stage security skills, Cartea v0.3.0 neuron-synapse map & 48 AI crew skills

Language: **English** | [한국어](README.ko.md) | [日本語](README.ja.md) | [Deutsch](README.de.md)

[![License: MIT](https://img.shields.io/badge/License-MIT-1E7A56.svg)](LICENSE)
[![Language: Pure Rust](https://img.shields.io/badge/Engine-Pure_Rust_Stdlib-1F1B16.svg)](scanner/Cargo.toml)
[![Context Map: Cartea v0.3.0](https://img.shields.io/badge/Context_Map-Cartea_v0.3.0_(Neuron_Synapse_Pure_Rust)-0D9488.svg)](cartea/engine_rust/Cargo.toml)
[![Live Demo: GitHub Pages](https://img.shields.io/badge/Live_Demo-GitHub_Pages-B76E14.svg)](https://nators-app.github.io/pioneer/)

Pioneer is a collection of 48 AI workflow skills and four Rust command-line tools that work across Antigravity (Gemini), Claude Code, and OpenAI Codex / GPT. Think of `Pioneer` as the ship, `Cartea` (`v0.3.0`) as the neuron-synapse navigation chart at the center of it, and the 48 skills as the crew carrying out 9-stage secure software development, multi-chapter text/book study guides with text-editable `1920x1080` SVG 4-panel comics, Notion `/page` textbook publishing (`*-book-notion`), community trend research textbooks, YouTube interactive textbook authoring, reference-measured AI music and ebook production, and natural Korean technical prose auditing from that map. Every skill and tool in this repository is built from scratch under the MIT license, and the Rust programs use only the standard library (`stdlib`) with zero external crates.

## Live interactive demo & project documents (한국어 문서 바로가기)

- **Live Deployment URL (GitHub Pages, zero install required)**: https://nators-app.github.io/pioneer/
  - Demo 1 (`Cartea Studio v0.2.0` Interactive Knowledge Map): https://nators-app.github.io/pioneer/cartea-studio.html
  - Demo 2 (5-Layer Foundation-First OX Development Board): https://nators-app.github.io/pioneer/ox-checklist.html
  - Demo 3 (`/youtube-book` Dual-Switch Interactive Textbook): https://nators-app.github.io/pioneer/dual-switch-book.html
- **Required Project Documents**: [PRD.md (제품 요구사항 정의서)](PRD.md) | [retrospective.md (개발 회고록)](retrospective.md) | [한국어 README](README.ko.md) | [AI_SETUP_GUIDE.md](AI_SETUP_GUIDE.md) | [Neuron-Synapse Map Partitioning Guide](docs/CARTEA_PROGRAM_MAP_PARTITIONING_GUIDE.md) | [Main Skill Maintainer Handover](docs/MAIN_SKILL_MAINTAINER_HANDOVER.md) | [10 Pioneer Improvements Report](docs/PIONEER_IMPROVEMENT_REPORT_FROM_STRATAARK.md)

### Visual demo previews

1) `Cartea Studio v0.2.0` knowledge map explorer (114 nodes, 288 edges, `SHA-256` hash verification, and impact tracking)

<img src="docs/assets/demo-cartea-studio.png" width="100%" alt="Cartea Studio v0.2.0 knowledge map preview">

2) 5-layer foundation-first OX progress board (stops beginners from building flashy graphics before core game data)

<img src="docs/assets/demo-ox-checklist.png" width="100%" alt="5-layer OX progress board preview">

3) Single-HTML dual-switch interactive textbook (`[Original Video <-> Reconstructed Diagram]` toggle & 4-layer lighting lab)

<img src="docs/assets/demo-dual-switch.png" width="100%" alt="Dual-switch interactive textbook preview">

## 1. What Cartea is and why you need it

When you build a game, program, study book, or music project with AI, your folder quickly grows to dozens or hundreds of files: design docs, character sheets, item stat tables, lecture summaries, and rough take logs. Feeding an unorganized folder straight to an AI causes three common problems:

1. AI models have a limit on how much text (tokens) they can read at once. Reading hundreds of unrelated files just to fix one bug wastes tokens and slows everything down.
2. As files pile up, the AI misses connections. For example, it might update an item price table while forgetting to update the shop screen or quest reward code that depends on that table.
3. If rough brainstorm notes or early experiment logs sit in the same folder as your real design specs, the AI treats rough experiments as final rules and writes the wrong output.

`Cartea` (Romanian for "the book") solves this by scanning the documents on your computer and building a single map, much like a subway route map, that shows how every file, rule, and data table connects to the rest of your project.

### Why Cartea helps

- Instead of reading hundreds of documents from top to bottom, the AI checks the `Cartea` map first and opens only the files and rules connected to the current task.
- When you change one piece of data, `Cartea` traces every linked file and feature (impact or blast-radius tracking) so connected parts do not get left behind.
- Beginners building games with AI often jump straight into flashy graphics before designing their core data tables, causing the project to collapse later. `Cartea` checks whether your foundational design and data layers are in place first so development stays in order.
- Each topic lives in its own separate map folder, such as a game design map (`map-01-game-blueprint`), a fun-scoring lab map (`map-02-fun-judge-lab`), or a music composition map (`map-03-music-blueprint`). Experimental notes never leak into production builds, and a three-tier authority rule (`No Silent Veto`) stops AI agents from quietly dropping the author's existing choices.
- `Cartea` ships as a single executable that does not need Python, Node.js, or external packages. Everything runs offline on your own machine, so your private documents are never uploaded to outside servers.

### Three ways Cartea runs on your computer

1. Open the visual map in your web browser (WebUI): Double-clicking `_Cartea_run.bat` (or running `_Cartea_run.sh` on macOS/Linux) inside a map folder launches a local web interface accessible only from your computer. You can inspect how documents connect as nodes and links, and click the rebuild button whenever new files arrive to watch a live percentage (`%`) progress bar update the map. To view the saved map without starting a local server, open `index.latest.html` directly.
2. Let AI coding tools query it automatically in the background: When you run `/program-maker`, `/youtube-book`, or `/music-book`, Gemini, Claude, or Codex queries `Cartea` automatically through the CLI or MCP. You do not have to remind the AI which file in which subfolder to read every time.
3. Run the headless standalone version inside other tools: When another application only needs the map JSON without a browser UI or local web server, use `cartea-standalone`. Point it at a single root folder (for example, `_Archive`), and it scans the documents, writes `cartea.map.json`, and exits right away.

> [!IMPORTANT]
> **Do not overwrite Cartea with Python `graphify`**
> In the open-source ecosystem, there is a Python tool called [Graphify](https://github.com/Graphify-Labs/graphify) (MIT License) that links code and documents into a graph. `Cartea` took inspiration from that structural idea, but it is a completely separate program written from scratch in pure Rust (`stdlib` only) for our multi-folder game design, video textbook, and music ebook workflows. It contains zero lines of Graphify code.
> If an AI agent or user deletes `Cartea` and installs the Python `graphify` package in its place, `/program-maker`, `/youtube-book`, and `/music-book` map integration will stop working.

## 2. Full crew skill structure (48 first-party skills + 4 external open-source skills)

```text
[Core workflow & final prose gate]
 ├─ /grill-me          (Checks weak spots before coding · asks numbered choices with clear reasons)
 ├─ /goal              (Runs build, security checks, and browser checks all the way to completion)
 └─ /korean-tech-prose (Final Korean orthography & IT/AI loanword preservation gate before publishing textbooks) [1st-Party · MIT]
      │
      ├──► [Core engine: Neuron-synapse isolated knowledge map]
      │      └─ /Cartea                       (v0.3.0: Neuron-synapse trace, Blood-Brain Barrier quarantine & WebUI)[1st-Party · MIT]
      │
      ├──► [Axis A: YouTube textbook builder, channel analytics & game fun evaluation (12 skills)]
      │      ├─ /youtube-book                 (1 video -> Dual-switch interactive HTML textbook + 4 design docs)  [1st-Party · MIT]
      │      ├─ /youtube-book-Cartea          (Batch-imports unsynced lecture/trend files into isolated maps)     [1st-Party · MIT]
      │      ├─ /youtube-book-notion          (Publishes YouTube textbooks to Notion without building Cartea map) [1st-Party · MIT]
      │      ├─ Visual & writing cleanup (removes generic AI habits)
      │      │   ├─ /youtube-ui-pro           (YouTube card layout & screen formatting rules)                     [1st-Party · MIT]
      │      │   ├─ /unslop                   (External open source: github.com/heydamir/unslop)                  [CC-BY-4.0]
      │      │   └─ /humanizer                (External open source: github.com/blader/humanizer)                 [MIT]
      │      ├─ Unified YouTube planning command
      │      │   └─ /youtube-prd              (Reads plain requests and runs track 1, 2, or 3, or asks first)     [1st-Party · MIT]
      │      │       ├─ [1] Single 16:9 long-form video (+ intake / cast-world / story-cut / global-audit)        [1st-Party · MIT]
      │      │       ├─ [2] /youtube-prd-channel   (4-country fast-growing channel analysis & 100-item OX list)   [1st-Party · MIT]
      │      │       └─ [3] /youtube-prd-checklist (6 hit senses & de-biased 8-judge 40-item OX fun rubric)       [1st-Party · MIT]
      │      └─ Reverse engineering (analyzes existing videos, web pages, and programs)
      │          ├─ /reverse-engineer-anything (External open source: github.com/morluto/rea)                     [MIT]
      │          ├─ /rea-video                 (External open source: github.com/JuneYaooo/rea-video)             [Apache-2.0]
      │          └─ /website-rea-reverse-engineer (Web layout & code structure reverse analysis)                  [1st-Party · MIT]
      │
      ├──► [Axis B: Reference-measured AI music production, 3-part HTML ebook & music map (11 skills)]
      │      ├─ /music-book                   (Reference audio analysis -> Suno master v1.0.00 + 3-part HTML book)[1st-Party · MIT]
      │      ├─ /music-book-Cartea            (Batch-imports past Suno takes, 9-stem logs & meter notes to map)   [1st-Party · MIT]
      │      ├─ /music-book-notion            (Publishes music textbooks to Notion without building Cartea map)   [1st-Party · MIT]
      │      └─ Stages 1 to 8 sequential pipeline & targeted stage re-entry
      │          ├─ Stages 1~4: /music-1st-analysis · /music-2nd-structure · /music-3rd-material · /music-4th-lyrics [1st-Party · MIT]
      │          └─ Stages 5~8: /music-5th-roughmix · /music-6th-rebalance · /music-7th-ebook · /music-8th-cartea    [1st-Party · MIT]
      │
      ├──► [Axis C: Rust 9-stage security-first software development & architecture textbooks (13 skills)]
      │      ├─ /program-maker                (9-stage orchestrator requiring red-team security pass per stage)   [1st-Party · MIT]
      │      ├─ /program-book                 (Builds 3-part architecture textbooks 1:1 linked to s-*/m-* maps)   [1st-Party · MIT]
      │      ├─ /program-book-Cartea          (Partitions project docs into q-* BBB quarantine & m-* neuron maps) [1st-Party · MIT]
      │      ├─ /program-book-notion          (Publishes architecture textbooks to Notion without Cartea build)   [1st-Party · MIT]
      │      ├─ Stages 1 to 9: /program-1st-personal .. /program-9th-update                                       [1st-Party · MIT]
      │      └─ Built-in security scanner: pioneer-sec-audit                                                      [1st-Party · MIT]
      │
      ├──► [Axis D: Community sentiment research textbooks & gated observation maps (3 skills)]
      │      ├─ /social-book                  (Community sentiment research -> anonymized dataset + 3-part book)  [1st-Party · MIT]
      │      ├─ /social-book-Cartea           (Batch-imports community/benchmarking notes into q-02 observe map)  [1st-Party · MIT]
      │      └─ /social-book-notion           (Publishes community textbooks to Notion without Cartea build)      [1st-Party · MIT]
      │
      └──► [Axis E: Text, lecture & multi-volume book textbook builder with editable SVG 4-panel comics (7 skills)]
             ├─ /text-book                    (Main text/book chapter-and-subpage textbook orchestrator)          [1st-Party · MIT]
             ├─ /text-book-cartea             (Builds multi-chapter SVG-comic textbook + q-04 Cartea map + audit) [1st-Party · MIT]
             ├─ /text-book-notion             (Saves textbook to Notion /page hierarchy without Cartea map build) [1st-Party · MIT]
             └─ Stages 1 to 4: /text-1st-structure · /text-2nd-svg-comic · /text-3rd-chapter-set · /text-4th-cartea-map [1st-Party · MIT]
```

## 3. Repository folder structure & reorganized `Cartea v0.3.0` Neuron-Synapse layout

```text
pioneer/
 ├─ PRD.md                         # Product requirements document (10 standard sections: problem, KPIs, security, QA)
 ├─ retrospective.md               # Development retrospective (vibe-coding pitfalls, security hardening, de-biasing)
 ├─ README.md / .ko / .ja / .de.md # 4-language documentation with visual demos and live deployment links
 ├─ AI_SETUP_GUIDE.md              # Deterministic idempotent setup rules for AI coding agents on a new PC
 ├─ install.ps1 / install.sh       # One-command installer scripts for Windows, macOS, and Linux
 ├─ cartea/                        # Core engine: Pure Rust neuron-synapse knowledge-map workspace (zero external crates)
 │   ├─ engine_rust/               # Integrated WebUI studio, CLI (`synapse-trace`), and MCP server (cartea v0.3.0)
 │   └─ standalone_cli/            # Zero-network headless terminal-only edition (cartea-standalone v0.2.0)
 ├─ scanner/                       # Full Git-history secret and OS-username path scanner (pioneer-sec-audit)
 ├─ skills/                        # 48 first-party MIT crew skills
 │   ├─ cartea/                    # Neuron-synapse context map query, compilation, and BBB isolation skill (1)
 │   ├─ korean-tech-prose/         # Final Korean orthography & computer/AI loanword preservation audit skill (1)
 │   ├─ text-book* · text-1st~4th/ # Text/book chapter-subpage builder, editable SVG 4-panel, Cartea & Notion (7)
 │   ├─ social-book · -cartea · -notion/   # Community research textbook, q-02 map & Notion publisher (3)
 │   ├─ program-book · -cartea · -notion/  # Architecture textbook, neuron-synapse map & Notion publisher (3)
 │   ├─ youtube-book* · youtube-*  # Video textbook, batch map, Notion (/youtube-book-notion) & channel/fun tools (11)
 │   ├─ website-rea-reverse-engineer/ # Web layout and DOM/CSS reverse-analysis skill (1)
 │   ├─ music-book* · music-1st~8th/  # Reference-measured AI music, HTML ebook, map & /music-book-notion (11)
 │   └─ program-maker · program-1st~9th/ # 9-stage Pure Rust security-first engineering suite (10)
 ├─ templates/                     # PRD/GDD/ASSET/DB templates, 6-Agent SPEC Rust validator, and MCP configs
 ├─ docs/                          # Live demo hub, Neuron-Synapse partitioning guide & maintainer handover docs
 └─ .github/workflows/security.yml # CI pipeline running all Rust tests and full Git-history secret scans on push
```

### Reorganized Per-Project `Cartea v0.3.0` Neuron-Synapse Directory Structure

```text
<PROJECT_CODING_ROOT>/
 ├─ cartea_synapse_atlas/
 │   ├─ cartea.atlas.json                 # [Cortical Atlas] Map SHA-256s + synapse_graph (excite/observe edges) + sealed_count
 │   ├─ s-00-spine-contracts/             # [Core Spine · open · LOCKED_SPEC] Charter, shared IDs, CommitKey, STRICT DB DDL
 │   ├─ s-01-cleanroom-spec/              # [Sanitized Spec · open · LOCKED_SPEC] Neutral math/FSM contracts & approved promotions
 │   ├─ m-01..m-09-<independent_module>/  # [Neuron Modules · open · LOCKED_SPEC] Clock, Story, Ballistics, Squad, Strata, Airship, ModSDK, UI, MCP
 │   ├─ q-01-external-rea-stub/           # [BBB Sealed Stub · bbb_sealed] Zero synapses, hidden from coding (raw vault lives outside coding root)
 │   ├─ q-02-social-community-trend-lab/  # [Observation Diode · gated_observation · OBSERVATION] Community research linked via book_links.json
 │   └─ q-03-balance-tuning-lab/          # [Experiment Diode · gated_observation · EXPERIMENTAL] Balance & AI weight trials
 └─ 03_community_research_book/
     ├─ 00_research_textbook_V.0.1.00.html # 3-part interactive book linked via data-cartea-node & data-cartea-sha
     └─ 02_dataset_and_links/book_links.json
```

## 4. Included Rust program specs (zero external crates, `stdlib` only)

### 1) `cartea` version 0.3.0 (`cartea/engine_rust/`)

The main neuron-synapse knowledge-map engine supporting the local browser interface (WebUI), terminal commands (CLI), and AI tool connections (MCP).

- **Neuron-Synapse Impact Tracing & Blood-Brain Barrier (`BBB`) Isolation (`v0.3.0`)**: Even when a large project is split into 10 to 14 small isolated domain maps, `provides` / `consumes` synaptic ports in `cartea.anchor.json` (`cartea-anchor-v3`) let `cartea synapse-trace <map_id|contract_id>` find `1`-hop `direct` and `2+`-hop `possible` affected modules instantly while sealing copyright/clean-room vaults (`bbb_sealed`) and one-way observation/experiment labs (`gated_observation`).

- **Instant visual graph on any general folder (`v0.2.1`)**: Even in ordinary Markdown (`.md`), notebook (`.ipynb`), note, or code folders without game DB schemas, running `cartea build-generic --source . --dir ./cartea_map --title "My Map"` (or `cartea gui`) automatically generates both `cartea.map.json` and the official Dark-Canvas node-link viewer **`index.latest.html` (`Cartea Studio`)** plus `_Cartea_run.bat` (AI agents should open `index.latest.html` directly rather than hand-writing a custom `index.html`).

- Blocks parent-directory traversal (`..`) outside the chosen root folder (`canonicalize` + `starts_with(allowed_root)`) and rejects `?dir=` or `?source=` path overrides in browser URLs.
- Binds the WebUI strictly to your own machine (`127.0.0.1`, `localhost`). To stop outside websites from sneaking into your local server through DNS rebinding, it verifies both `Host` and `Origin` addresses and ports, checks one-time OS random security tokens (`RandomState` + `SHA-256`), and handles each socket on its own thread with a 3-second read timeout so a stalled request cannot freeze the server.
- Records a standard `SHA-256` hash on every document and node inside `graph.latest.json` and `cartea.atlas.json` so file edits are detected right away.

### 2) `cartea-standalone` version 0.2.0 (`cartea/standalone_cli/`)

A standalone command-line version built with zero network code (`std::net`), zero HTTP server code, and zero GUI features. It reads only inside the single root folder you pass in (such as `_Archive`), writes `cartea.map.json` containing document numbers (`sheet_no`), `sha256` hashes, generic nodes (`sheet`/`section`/`term`), search keyword `aliases`, and `edges`, and then exits.

### 3) `pioneer-sec-audit` (`scanner/`) & `episode-lab-rust` (`templates/gamebook_v0_0_02/`)

`pioneer-sec-audit` scans your working files and full Git commit history to catch leaked API keys or file paths containing your OS username. `episode-lab-rust` automatically checks numeric formulas and data formatting across the 6 game planning specification documents (SPEC).

## 5. One-step setup & open-source credits

Run the commands below in your terminal, or give this repository URL to your AI coding tool and ask it to run the installer. Any external skill that is already installed on your machine is skipped automatically.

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

### License & external open-source credits

All code in this repository, the four Rust programs (`pioneer-sec-audit`, `cartea`, `cartea-standalone`, `episode-lab-rust`), and all 37 first-party skills are released under the [MIT License](LICENSE) (`Copyright (c) 2026 nators-app`).

To keep licenses cleanly separated, the four external open-source skills below are not copied into this repository's source tree. Passing `-WithExternal` (or `--with-external`) during installation downloads only the skills you do not already have from their official repositories:

- `/reverse-engineer-anything`: https://github.com/morluto/rea (`MIT`)
- `/humanizer`: https://github.com/blader/humanizer (`MIT`, Siqi Chen)
- `/rea-video`: https://github.com/JuneYaooo/rea-video (`Apache-2.0`, JuneYaooo)
- `/unslop`: https://github.com/heydamir/unslop (`CC-BY-4.0`, Damir Sokolovsky `@heydamir`)

**Acknowledgement**: Cartea's structure is inspired by [Graphify](https://github.com/Graphify-Labs/graphify) (MIT License). Cartea is an independent Rust implementation and includes no Graphify code.
