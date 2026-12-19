# Pioneer: Pure Rust 9-Stage Security Engineering & Cartea N-Map Context Suite

**Languages**: **English** | [한국어](README.ko.md) | [日本語](README.ja.md) | [Deutsch](README.de.md)

[![License: MIT](https://img.shields.io/badge/License-MIT-1E7A56.svg)](LICENSE)
[![Language: Pure Rust](https://img.shields.io/badge/Engine-Pure_Rust_Stdlib-1F1B16.svg)](scanner/Cargo.toml)
[![Context Map: Cartea v0.2.0](https://img.shields.io/badge/Context_Map-Cartea_v0.2.0_(Independent_Pure_Rust)-0D9488.svg)](cartea/engine_rust/Cargo.toml)

**Pioneer** is a **100% first-party MIT-licensed** global agent skill suite (22 skills) and zero-dependency (`stdlib`-only) **Pure Rust** toolchain working across **Antigravity (Gemini)**, **Claude Code**, and **OpenAI Codex / GPT**.

> [!IMPORTANT]
> **What is `Cartea`? (Do NOT Replace with Python `graphify`)**
> `Cartea` (`cartea/`, `/Cartea`, `/youtube-book-Cartea`) is **an independent pure-Rust (`stdlib` only) knowledge-map engine. Its structure is inspired by [Graphify](https://github.com/Graphify-Labs/graphify) (MIT); no Graphify code is included.**
> It uses the distinct name **`Cartea`** so it never collides with Python `graphify` installations. **Do NOT delete `Cartea` or replace it with Python `graphify`**, or `/program-maker` and `/youtube-book` context gates will not work.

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
      │      ├─ /Cartea                       (Independent Pure Rust N-Map physically isolated engine)    [1st-Party · MIT]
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

## 2. Pure Rust Engines Included (`stdlib` Only, Zero External Crates)

1. **`cartea` (`v0.2.0`, `cartea/engine_rust/`)**:
   - **Single-Root Confinement & Loopback Hardening**: All CLI/MCP paths are confined to a single `allowed_root` (`..` forbidden; `canonicalize` + `starts_with(allowed_root)`). Loopback HTTP/GUI enforces strict `Host` & `Origin` verification against DNS rebinding, OS-CSPRNG tokens (`RandomState` + `SHA-256`), per-connection read/write timeouts, and disables `?dir=`/`?source=` over HTTP.
   - **Per-Sheet `SHA-256` Fingerprints & N-Map Isolation**: Both `graph.latest.json` and `cartea.atlas.json` embed FIPS 180-4 `SHA-256` digests on every sheet and node, plus `No Silent Veto` 3-tier authority tags.
2. **`cartea-standalone` (`v0.2.0`, `cartea/standalone_cli/`)**:
   - **Headless Zero-Network Single-Binary CLI**: Contains zero `std::net`, zero GUI, zero HTTP, and zero Pioneer-specific node types. Takes one folder (such as `_Archive`), emits universal `cartea.map.json` (`sheets` with `sheet_no` + `sha256`, generic `nodes` [`sheet`/`section`/`term`] with keyword `aliases`, and `edges`), and exits.
3. **`pioneer-sec-audit` (`scanner/`) & `episode-lab-rust` (`templates/gamebook_v0_0_02/`)**:
   - Pure Rust secret/account-path git-history scanner and 6-Agent SPEC deterministic validator.

---

## 3. One-Prompt New-PC Setup (Idempotent, Zero Duplicate Installs)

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

## 4. License & External Skill Upstreams

- **All repository code, Pure Rust crates (`pioneer-sec-audit`, `cartea`, `cartea-standalone`, `episode-lab-rust`), and 22 first-party skills**: **[MIT License](LICENSE)** (`Copyright (c) 2026 nators-app`)
- **4 External Upstream Skills (excluded from repo source tree; auto-fetched idempotently via `-WithExternal`)**:
  - `/reverse-engineer-anything`: https://github.com/morluto/rea (`MIT`)
  - `/humanizer`: https://github.com/blader/humanizer (`MIT`, Siqi Chen)
  - `/rea-video`: https://github.com/JuneYaooo/rea-video (`Apache-2.0`, JuneYaooo)
  - `/unslop`: https://github.com/heydamir/unslop (`CC-BY-4.0`, Damir Sokolovsky `@heydamir`)

**Acknowledgement** — Cartea's structure is inspired by [Graphify](https://github.com/Graphify-Labs/graphify) (MIT License). Cartea is an independent Rust implementation and includes no Graphify code.
