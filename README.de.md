# Pioneer: Reine Rust-9-Stufen-Sicherheitsentwicklung & Cartea Multi-Layer-Kontextkarten-Suite

**Sprachauswahl**: [English](README.md) | [한국어](README.ko.md) | [日本語](README.ja.md) | **Deutsch**

[![License: MIT](https://img.shields.io/badge/License-MIT-1E7A56.svg)](LICENSE)
[![Language: Pure Rust](https://img.shields.io/badge/Engine-Pure_Rust_Stdlib-1F1B16.svg)](scanner/Cargo.toml)
[![Context Map: Cartea v0.2.0](https://img.shields.io/badge/Context_Map-Cartea_v0.2.0_(Independent_Pure_Rust)-0D9488.svg)](cartea/engine_rust/Cargo.toml)

**Pioneer** ist eine vollständig unter der **MIT-Lizenz** veröffentlichte globale KI-Agenten-Skill-Suite (22 eigene Skills) sowie eine komplett abhängigkeitsfreie (**Pure Rust**, ausschließlich `stdlib`) Engineering-Toolchain für **Antigravity (Gemini)**, **Claude Code** und **OpenAI Codex / GPT**.

> [!IMPORTANT]
> **Was ist `Cartea`? (Bitte NICHT durch Python-`graphify` ersetzen oder löschen)**
> `Cartea` (`cartea/`, `/Cartea`, `/youtube-book-Cartea`) ist **eine eigenständige Wissens- und Kontextkarten-Engine in reinem Rust (nur `stdlib`). Ihre Struktur ist von [Graphify](https://github.com/Graphify-Labs/graphify) (MIT-Lizenz) inspiriert; es ist kein Graphify-Code enthalten.**
> Der eigenständige Name **`Cartea`** verhindert Namens- und Installationskonflikte mit bestehenden Python-`graphify`-Paketen. **Löschen Sie `Cartea` nicht und ersetzen Sie es nicht durch das Python-Paket `graphify`**, da sonst die Sicherheits- und Kontextschranken von `/program-maker` und `/youtube-book` nicht mehr funktionieren.

---

## 1. Vollständiger Skill-Baum & Lizenzarchitektur (22 eigene MIT-Skills + 4 externe Referenzen)

```text
[Übergeordnete Ausführungssteuerung]
 ├─ /grill-me   (Vorab-Schwachstellenanalyse · nummerierte Optionen mit klarer Empfehlungsbegründung)
 └─ /goal       (Autonome Fertigstellung bis zum Bestehen aller Compiler-, Sicherheits- und Browser-Prüfungen)
      │
      ├──► [Achse A: Lehrbuch-Erstellung & Batch-Kontextkarten]
      │      ├─ /youtube-book                 (1 Video -> Interaktives Dual-Switch-HTML-Lehrbuch + 4 Spezifikationen) [Eigenentwicklung · MIT]
      │      ├─ /youtube-book-Cartea          (Eigenständiger Batch-Import offener Analysen in isolierte Karten)      [Eigenentwicklung · MIT]
      │      ├─ /Cartea                       (Eigenständige Pure-Rust-Engine für physisch isolierte N-Karten)        [Eigenentwicklung · MIT]
      │      ├─ Visuelle & sprachliche Qualitätsregeln
      │      │   ├─ /youtube-ui-pro                                                                                   [Eigenentwicklung · MIT]
      │      │   ├─ /unslop                   (Upstream: github.com/heydamir/unslop)                                  [Extern · CC-BY-4.0]
      │      │   └─ /humanizer                (Upstream: github.com/blader/humanizer)                                 [Extern · MIT]
      │      ├─ 1-Befehl-YouTube-Hauptrouter (Parent Hub)
      │      │   └─ /youtube-prd              (Erkennt natürliche Sprache und verzweigt automatisch in 1 / 2 / 3)     [Eigenentwicklung · MIT]
      │      │       ├─ [1] Einzelnes 16:9-Video (+ intake / cast-world / story-cut / global-audit)                   [Eigenentwicklung · MIT]
      │      │       ├─ [2] /youtube-prd-channel   (4-Länder-Kanalforensik KR·US·JP·DE & 100-Punkte-OX-Masterplan)    [Eigenentwicklung · MIT]
      │      │       └─ [3] /youtube-prd-checklist (6-Sinne-Filter & entzerrte 8-Juroren-40-OX-Spielspaßprüfung)      [Eigenentwicklung · MIT]
      │      └─ Reverse-Engineering-Module
      │          ├─ /reverse-engineer-anything (Upstream: github.com/morluto/rea)                                     [Extern · MIT]
      │          ├─ /rea-video                 (Upstream: github.com/JuneYaooo/rea-video)                             [Extern · Apache-2.0]
      │          └─ /website-rea-reverse-engineer                                                                     [Eigenentwicklung · MIT]
      │
      └──► [Achse B: Reine Rust-9-Stufen-Sicherheitsentwicklung] /program-maker                                       [Eigenentwicklung · MIT]
             ├─ Zwei-Sitzungs- & N-Karten-Isolation: Liest bei der Entwicklung ausschließlich die `role=blueprint`-Karte
             ├─ Stufen 1~9: /program-1st-personal .. /program-9th-update                                              [Eigenentwicklung · MIT]
             └─ Integrierter Pure-Rust-Sicherheitsscanner: pioneer-sec-audit                                          [Eigenentwicklung · MIT]
```

---

## 2. Enthaltene Pure-Rust-Engines (nur `stdlib`, null externe Abhängigkeiten)

1. **`cartea` (`v0.2.0`, `cartea/engine_rust/`)**:
   - **Strikte Einzelwurzel-Begrenzung & Loopback-Härtung**: Alle CLI- und MCP-Pfade sind auf ein einziges `allowed_root`-Verzeichnis beschränkt (`..` ist gesperrt; Prüfung per `canonicalize` + `starts_with(allowed_root)`). Der lokale HTTP-/GUI-Server erzwingt eine strikte `Host`- und `Origin`-Prüfung gegen DNS-Rebinding, nutzt BS-Zufallstokens (`RandomState` + `SHA-256`), setzt Lese-/Schreib-Timeouts pro Verbindung und sperrt `?dir=`- sowie `?source=`-Parameter über HTTP.
   - **`SHA-256`-Fingerabdrücke pro Blatt & Physische N-Karten-Isolation**: Sowohl `graph.latest.json` als auch `cartea.atlas.json` speichern standardkonforme FIPS-180-4-`SHA-256`-Prüfsummen für jedes einzelne Blatt (`sheets[]`) und jeden Knoten (`nodes[]`) sowie `No Silent Veto`-Autoritätsstufen.
2. **`cartea-standalone` (`v0.2.0`, `cartea/standalone_cli/`)**:
   - **Netzwerkfreie Headless-CLI-Einzeldatei**: Enthält null Zeilen `std::net`, kein GUI, keinen HTTP-Server, keinen Browser-Aufruf und keine Pioneer-spezifischen Knotentypen (`#![forbid(unsafe_code)]`). Liest ausschließlich innerhalb eines übergebenen Wurzelordners (z. B. `_Archive`), erzeugt `cartea.map.json` (`sheets` mit `sheet_no` + `sha256`, universelle `nodes` [`sheet`/`section`/`term`] samt Schlüsselwort-`aliases` sowie `edges`) und beendet sich sofort.
3. **`pioneer-sec-audit` (`scanner/`) & `episode-lab-rust` (`templates/gamebook_v0_0_02/`)**:
   - Pure-Rust-Scanner für Geheimschlüssel, Benutzerpfade und die gesamte Git-Historie (`--git-history`) sowie deterministischer Validator für 6-Agenten-Spieldesign-Spezifikationen.

---

## 3. Ein-Befehl-Einrichtung auf einem neuen PC (idempotent, ohne Duplikate)

Anweisung an Claude Code, Antigravity oder Codex auf einem neuen Rechner:
> `"Klone https://github.com/nators-app/pioneer und führe gemäß AI_SETUP_GUIDE.md die globale Installation der 22 eigenen MIT-Skills, der Pure-Rust-Binärdateien (pioneer-sec-audit, cartea, cartea-standalone) sowie der 4 externen Skills aus (bereits vorhandene Skills überspringen)."`

Oder direkt im Terminal:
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

## 4. Lizenz & Externe Upstream-Quellen

- **Gesamter Repository-Quellcode, alle 4 Pure-Rust-Crates (`pioneer-sec-audit`, `cartea`, `cartea-standalone`, `episode-lab-rust`) und alle 22 eigenen Skills**: **[MIT License](LICENSE)** (`Copyright (c) 2026 nators-app`)
- **4 externe Referenz-Skills (nicht im Repository-Quellbaum enthalten; werden bei `-WithExternal` nur dann von der offiziellen Quelle geladen, wenn sie lokal noch fehlen)**:
  - `/reverse-engineer-anything`: https://github.com/morluto/rea (`MIT`)
  - `/humanizer`: https://github.com/blader/humanizer (`MIT`, Siqi Chen)
  - `/rea-video`: https://github.com/JuneYaooo/rea-video (`Apache-2.0`, JuneYaooo)
  - `/unslop`: https://github.com/heydamir/unslop (`CC-BY-4.0`, Damir Sokolovsky `@heydamir`)

**Danksagung** — Die Struktur von Cartea ist von [Graphify](https://github.com/Graphify-Labs/graphify) (MIT-Lizenz) inspiriert. Cartea ist eine eigenständige Rust-Implementierung und enthält keinen Code von Graphify.
