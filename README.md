# Pioneer: Rust 9-stage security skills & Cartea knowledge map tools

Language: **English** | [한국어](README.ko.md) | [日本語](README.ja.md) | [Deutsch](README.de.md)

[![License: MIT](https://img.shields.io/badge/License-MIT-1E7A56.svg)](LICENSE)
[![Language: Pure Rust](https://img.shields.io/badge/Engine-Pure_Rust_Stdlib-1F1B16.svg)](scanner/Cargo.toml)
[![Context Map: Cartea v0.2.0](https://img.shields.io/badge/Context_Map-Cartea_v0.2.0_(Independent_Pure_Rust)-0D9488.svg)](cartea/engine_rust/Cargo.toml)

Pioneer is a collection of 31 AI workflow skills and four Rust command-line tools that work across Antigravity (Gemini), Claude Code, and OpenAI Codex / GPT. Think of `Pioneer` as the ship, `Cartea` as the core engine and navigation chart at the center of it, and the 31 skills as the crew carrying out planning, security checks, coding, music production, and textbook building from that map. Every skill and tool in this repository is built from scratch under the MIT license, and the Rust programs use only the standard library (`stdlib`) with zero external crates.

## 1. What Cartea is and why you need it

When you build a game or a large program with AI, your project quickly grows to dozens or hundreds of files: design docs, character sheets, item stat tables, lecture summaries, and rough brainstorm notes. Feeding an unorganized folder straight to an AI causes three common problems:

1. AI models have a limit on how much text (tokens) they can read at once. Reading hundreds of unrelated files just to fix one inventory bug wastes tokens and slows everything down.
2. As files pile up, the AI misses connections. For example, it might update an item price table while forgetting to update the shop screen or quest reward code that depends on that table.
3. If rough brainstorm notes or YouTube study notes sit in the same folder as your real game design specs, the AI treats experimental ideas as final rules and writes the wrong code.

`Cartea` (Romanian for "the book") solves this by scanning the documents on your computer and building a single map, much like a subway route map, that shows how every file, rule, and data table connects to the rest of your project.

### Why Cartea helps

- Instead of reading hundreds of documents from top to bottom, the AI checks the `Cartea` map first and opens only the files and rules connected to the current task.
- When you change one piece of data, `Cartea` traces every linked file and feature (impact or blast-radius tracking) so connected parts do not get left behind.
- Beginners building games with AI often jump straight into flashy graphics before designing their core data tables, causing the project to collapse later. `Cartea` checks whether your foundational design and data layers are in place first so development stays in order.
- Each topic lives in its own separate map folder, such as a real game design map (`blueprint`), an experimental fun-scoring lab map (`judge_lab`), or a study-notes map. Experimental notes never leak into production builds, and a three-tier authority rule (`No Silent Veto`) stops AI agents from quietly dropping the author's existing design choices.
- `Cartea` ships as a single executable that does not need Python, Node.js, or external packages. Everything runs offline on your own machine, so your private design documents are never uploaded to outside servers.

### Three ways Cartea runs on your computer

1. Open the visual map in your web browser (WebUI): Double-clicking `_Cartea_run.bat` (or running `_Cartea_run.sh` on macOS/Linux) inside a map folder launches a local web interface accessible only from your computer. You can inspect how documents connect as nodes and links, and click the rebuild button whenever new files arrive to watch a live percentage (`%`) progress bar update the map. To view the saved map without starting a local server, open `index.latest.html` directly.
2. Let AI coding tools query it automatically in the background: When you run `/program-maker` to build software or `/youtube-book` to turn a video into a study guide, Gemini, Claude, or Codex queries `Cartea` automatically through the CLI or MCP. You do not have to remind the AI which file in which subfolder to read every time.
3. Run the headless standalone version inside other tools: When another application only needs the map JSON without a browser UI or local web server, use `cartea-standalone`. Point it at a single root folder (for example, `_Archive`), and it scans the documents, writes `cartea.map.json`, and exits right away.

> [!IMPORTANT]
> **Do not overwrite Cartea with Python `graphify`**
> In the open-source ecosystem, there is a Python tool called [Graphify](https://github.com/Graphify-Labs/graphify) (MIT License) that links code and documents into a graph. `Cartea` took inspiration from that structural idea, but it is a completely separate program written from scratch in pure Rust (`stdlib` only) for our multi-folder game design and textbook workflow. It contains zero lines of Graphify code.
> If an AI agent or user deletes `Cartea` and installs the Python `graphify` package in its place, `/program-maker` and `/youtube-book` map integration will stop working.

## 2. Full skill structure (31 first-party skills + 4 external open-source skills)

```text
[Core workflow rules]
 ├─ /grill-me   (Checks weak spots before coding · asks numbered choices with clear reasons)
 └─ /goal       (Runs build, security checks, and browser checks all the way to completion)
      │
      ├──► [Axis A: YouTube textbook builder & topic-isolated knowledge maps]
      │      ├─ /youtube-book                 (1 video -> Dual-switch interactive HTML textbook + 4 design docs) [1st-Party · MIT]
      │      ├─ /youtube-book-Cartea          (Batch-imports unsynced analysis files into isolated Cartea maps)  [1st-Party · MIT]
      │      ├─ /Cartea                       (Topic-isolated Rust knowledge map engine & local WebUI studio)    [1st-Party · MIT]
      │      ├─ Visual & writing cleanup (removes generic AI habits)
      │      │   ├─ /youtube-ui-pro           (YouTube card layout & screen formatting rules)                    [1st-Party · MIT]
      │      │   ├─ /unslop                   (External open source: github.com/heydamir/unslop)                 [CC-BY-4.0]
      │      │   └─ /humanizer                (External open source: github.com/blader/humanizer)                [MIT]
      │      ├─ Unified YouTube planning command
      │      │   └─ /youtube-prd              (Reads plain requests and runs track 1, 2, or 3, or asks first)    [1st-Party · MIT]
      │      │       ├─ [1] Single 16:9 long-form video (+ intake / cast-world / story-cut / global-audit)       [1st-Party · MIT]
      │      │       ├─ [2] /youtube-prd-channel   (4-country fast-growing channel analysis & 100-item OX list)  [1st-Party · MIT]
      │      │       └─ [3] /youtube-prd-checklist (6 hit senses & de-biased 8-judge 40-item OX fun rubric)      [1st-Party · MIT]
      │      └─ Reverse engineering (analyzes existing videos, web pages, and programs)
      │          ├─ /reverse-engineer-anything (External open source: github.com/morluto/rea)                    [MIT]
      │          ├─ /rea-video                 (External open source: github.com/JuneYaooo/rea-video)            [Apache-2.0]
      │          └─ /website-rea-reverse-engineer (Web layout & structure reverse analysis)                      [1st-Party · MIT]
      │
      ├──► [Axis B: Rust 9-stage security-first development] /program-maker                                      [1st-Party · MIT]
      │      ├─ Folder isolation rule: Production game coding reads only the Cartea `role=blueprint` design map, never human textbooks or experimental judge maps
      │      ├─ Stages 1 to 9: /program-1st-personal .. /program-9th-update                                      [1st-Party · MIT]
      │      └─ Built-in security scanner: pioneer-sec-audit                                                     [1st-Party · MIT]
      │
      └──► [Axis C: Reference-measured AI music production & unified HTML e-book builder] /music-book            [1st-Party · MIT]
             ├─ Detour-free 8-stage pipeline with stage re-entry: /music-1st-analysis .. /music-8th-cartea       [1st-Party · MIT]
             │   (1st-analysis -> 2nd-structure -> 3rd-material -> 4th-lyrics -> 5th-roughmix -> 6th-rebalance -> 7th-ebook -> 8th-cartea)
             └─ Cartea memory: Persists measured meter, Korean prosody, stem balance, and fork-rebalance lessons in an isolated music blueprint map
```

## 3. Included Rust program specs (zero external crates, `stdlib` only)

### 1) `cartea` version 0.2.0 (`cartea/engine_rust/`)

The main knowledge-map engine supporting the local browser interface (WebUI), terminal commands (CLI), and AI tool connections (MCP).

- Blocks parent-directory traversal (`..`) outside the chosen root folder (`canonicalize` + `starts_with(allowed_root)`) and rejects `?dir=` or `?source=` path overrides in browser URLs.
- Binds the WebUI strictly to your own machine (`127.0.0.1`, `localhost`). To stop outside websites from sneaking into your local server through DNS rebinding, it verifies both `Host` and `Origin` addresses and ports, checks one-time OS random security tokens (`RandomState` + `SHA-256`), and handles each socket on its own thread with a 3-second read timeout so a stalled request cannot freeze the server.
- Records a standard `SHA-256` hash on every document and node inside `graph.latest.json` and `cartea.atlas.json` so file edits are detected right away.

### 2) `cartea-standalone` version 0.2.0 (`cartea/standalone_cli/`)

A standalone command-line version built with zero network code (`std::net`), zero HTTP server code, and zero GUI features. It reads only inside the single root folder you pass in (such as `_Archive`), writes `cartea.map.json` containing document numbers (`sheet_no`), `sha256` hashes, generic nodes (`sheet`/`section`/`term`), search keyword `aliases`, and `edges`, and then exits.

### 3) `pioneer-sec-audit` (`scanner/`) & `episode-lab-rust` (`templates/gamebook_v0_0_02/`)

`pioneer-sec-audit` scans your working files and full Git commit history to catch leaked API keys or file paths containing your OS username. `episode-lab-rust` automatically checks numeric formulas and data formatting across the 6 game planning specification documents (SPEC).

## 4. One-step setup on a new computer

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

## 5. License & external open-source credits

All code in this repository, the four Rust programs (`pioneer-sec-audit`, `cartea`, `cartea-standalone`, `episode-lab-rust`), and all 31 first-party skills are released under the [MIT License](LICENSE) (`Copyright (c) 2026 nators-app`).

To keep licenses cleanly separated, the four external open-source skills below are not copied into this repository's source tree. Passing `-WithExternal` (or `--with-external`) during installation downloads only the skills you do not already have from their official repositories:

- `/reverse-engineer-anything`: https://github.com/morluto/rea (`MIT`)
- `/humanizer`: https://github.com/blader/humanizer (`MIT`, Siqi Chen)
- `/rea-video`: https://github.com/JuneYaooo/rea-video (`Apache-2.0`, JuneYaooo)
- `/unslop`: https://github.com/heydamir/unslop (`CC-BY-4.0`, Damir Sokolovsky `@heydamir`)

**Acknowledgement**: Cartea's structure is inspired by [Graphify](https://github.com/Graphify-Labs/graphify) (MIT License). Cartea is an independent Rust implementation and includes no Graphify code.
