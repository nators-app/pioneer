# cartea-find: Sicherheitsgehärtete Suchmaschine für Cartea-Karten

[English](README.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · Deutsch

`cartea-find` liest eine Cartea-Karte (`cartea.map.json`) und liefert für ein Stichwortbündel ohne KI-Aufruf **Dokument · Abschnitt · Zeilenbereich · Nachbarabschnitte** in Punktereihenfolge. Die Engine erfüllt den JSON-Adaptervertrag **`cartea-find/adapter-1`**.

- Reine Rust-Standardbibliothek (`0` externe Crates) · `#![forbid(unsafe_code)]`
- Kein Netzwerk · keine Schreibzugriffe · kein KI-Aufruf
- 4-stufiger Suchschutz (`cartea-sec/1`): Blockiert Pfadausbrüche, reservierte Windows-Gerätenamen (`CON`, `NUL` usw.), Geheimdateien (`.env*`, `*.pem` usw.) sowie `bbb_sealed`-Ordner, schwärzt API-Schlüssel, personenbezogene Daten und Benutzerpfade bereits vor der Indizierung, entschärft indirekte Prompt-Injections (`hxxps://`) und enthält `--sec-selftest`.

## Verwendung

```bash
cartea-find --root <Ordner> "Rückgaberegeln | Inventargewicht"
cartea-find --root <Ordner> --open "docs/policy.md:42-67"
cartea-find --docs bundle.jsonl --map cartea.map.json --json "Frage"
cartea-find --sec-selftest
```

Wichtige Optionen: `--top` (Standard 5) · `--near` (Standard 2) · `--show pointer|lines|full` (Standard pointer) · `--budget` (Standard 20000) · `--guard mark|strict` · `--deny <Datei>` · `--sec-selftest` · `--json`.

## Bauen und Prüfen

```bash
cargo test --release
cargo build --release
./target/release/cartea-find --sec-selftest
```

## Lizenz

MIT ([LICENSE](LICENSE)). Die Struktur von Cartea ist von [Graphify](https://github.com/safishamsi/graphify) (MIT-Lizenz) inspiriert; Cartea ist eine eigenständige Rust-Implementierung und enthält keinen Graphify-Code.
