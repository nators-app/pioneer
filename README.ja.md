# Pioneer: 純粋Rust 9段階セキュリティ開発 & Cartea 多層物理隔離コンテキスト地図スイート

**言語選択**: [English](README.md) | [한국어](README.ko.md) | **日本語** | [Deutsch](README.de.md)

[![License: MIT](https://img.shields.io/badge/License-MIT-1E7A56.svg)](LICENSE)
[![Language: Pure Rust](https://img.shields.io/badge/Engine-Pure_Rust_Stdlib-1F1B16.svg)](scanner/Cargo.toml)
[![Context Map: Cartea v0.2.0](https://img.shields.io/badge/Context_Map-Cartea_v0.2.0_(Independent_Pure_Rust)-0D9488.svg)](cartea/engine_rust/Cargo.toml)

**Pioneer** は、**Antigravity (Gemini)**、**Claude Code**、**OpenAI Codex / GPT** で共通動作する **100%独自開発・MITライセンス** のグローバルスキルセット（22種）および外部クレート依存ゼロ（`stdlib` のみ）の **純粋Rust (Pure Rust)** エンジニアリングツール群です。

> [!IMPORTANT]
> **`Cartea` に関する重要なお知らせ（Python版 `graphify` で上書き・削除しないでください）**
> `Cartea`（`cartea/`、`/Cartea`、`/youtube-book-Cartea`）は、**[Graphify](https://github.com/Graphify-Labs/graphify)（MITライセンス）の構造から着想を得てゼロから純粋Rust（`stdlib` のみ）で実装した独立した知識地図エンジンであり、Graphify のコードは一切含まれていません。**
> Python版 `graphify` との競合を防ぐため `Cartea` という固有名称を採用しています。**`Cartea` を削除してPython版 `graphify` に置き換えると `/program-maker` および `/youtube-book` の連携が動作しなくなりますのでご注意ください。**

---

## 1. スキルツリーと純粋Rustエンジン構成（独自MIT 22種 + 外部参照 4種）

- **`cartea` (`v0.2.0`) & `cartea-standalone` (`v0.2.0`)**: 単一許可ルート拘束（`..` 禁止）、DNSリバインディング防御（`Host`/`Origin` 検証）、OS乱数トークン、ソケット読取タイムアウト、シート単位の `SHA-256` フィンガープリントを備えた `cartea` と、ネットワーク・GUI一切なしの単一CLIバイナリ版 `cartea-standalone`（`cartea/standalone_cli/`）を同梱しています。
- **`/youtube-prd` 親ハブルーター**: `/youtube-prd` と自然文を入力するだけで、`[1] 単一16:9動画制作`、`[2] /youtube-prd-channel（4カ国急成長チャンネル100問OX分析）`、`[3] /youtube-prd-checklist（6感覚＆汎用8審査員40問OX面白さ検証）` を自動分岐します。
- **`/program-maker`（1st〜9th）+ `pioneer-sec-audit`**: 実戦ゲーム開発時は `Cartea` の `role=blueprint` 本地図のみを参照し、9段階のセキュリティゲートを通過して純粋Rustで構築します。

---

## 2. 新しいPCでのワンプロンプト自動セットアップ（重複スキップ対応）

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

## 3. ライセンスおよび外部参照スキル出典

- **本リポジトリ収録の全コード・純粋Rustエンジン4種（`pioneer-sec-audit`, `cartea`, `cartea-standalone`, `episode-lab-rust`）・独自スキル22種**: **[MIT License](LICENSE)** (`Copyright (c) 2026 nators-app`)
- **外部参照スキル4種（本リポジトリにはソース非同梱・`-WithExternal` 実行時に未導入項目のみ公式GitHubから自動取得）**:
  - `/reverse-engineer-anything`: https://github.com/morluto/rea (`MIT`)
  - `/humanizer`: https://github.com/blader/humanizer (`MIT`, Siqi Chen)
  - `/rea-video`: https://github.com/JuneYaooo/rea-video (`Apache-2.0`, JuneYaooo)
  - `/unslop`: https://github.com/heydamir/unslop (`CC-BY-4.0`, Damir Sokolovsky `@heydamir`)

**謝辞** — Cartea の構造は [Graphify](https://github.com/Graphify-Labs/graphify)（MIT ライセンス）から着想を得ています。Cartea は Rust による独立した実装であり、Graphify のコードは含まれていません。
