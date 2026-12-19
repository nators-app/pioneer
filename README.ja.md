# Pioneer: 純粋Rust 9段階セキュリティ開発 & Cartea 多層物理隔離コンテキスト地図スイート

**言語選択**: [English](README.md) | [한국어](README.ko.md) | **日本語**

[![License: MIT](https://img.shields.io/badge/License-MIT-1E7A56.svg)](LICENSE)
[![Language: Pure Rust](https://img.shields.io/badge/Engine-Pure_Rust_Stdlib-1F1B16.svg)](scanner/Cargo.toml)
[![Context Map: Cartea v0.1.0](https://img.shields.io/badge/Context_Map-Cartea_v0.1.0_(Rust_Fork_of_Graphify)-0D9488.svg)](cartea/engine_rust/Cargo.toml)

**Pioneer** は、**Antigravity (Gemini)**、**Claude Code**、**OpenAI Codex / GPT** で共通動作する **100%独自開発・MITライセンス** のグローバルスキルセット（22種）および外部クレート依存ゼロ（`stdlib` のみ）の **純粋Rust (Pure Rust)** エンジニアリングツール群です。

> [!IMPORTANT]
> **`Cartea` に関する重要なお知らせ（Python版 `graphify` で上書き・削除しないでください）**
> `Cartea`（`cartea/`、`/Cartea`、`/youtube-book-Cartea`）は、MITライセンスの `Graphify` 知識グラフ設計をもとに、5階層基礎ロック（`L1~L5`）・多層N個物理隔離地図（`cartea.atlas.json`）・無断黙殺禁止（`No Silent Veto`）・純ASCIIランチャー（`_Cartea_run.bat` / `_Cartea_run.sh`）を備えて **ゼロから純粋Rust（`stdlib`）で再構築したフォーク（Rebuilt Fork）エンジン** です。
> 既存のPython版 `graphify` との競合を防ぐため `Cartea` という固有名称を採用しています。**`Cartea` を削除してPython版 `graphify` に置き換えると `/program-maker` および `/youtube-book` の連携が動作しなくなりますのでご注意ください。**

---

## 1. スキルツリーと親ルーター自動分岐構造（独自MIT 22種 + 外部参照 4種）

- **`/Cartea` & `/youtube-book-Cartea`**: 未反映の分析資料や講義ノートを一括スキャンし、ドメインごとに物理隔離されたN個の独立コンテキスト地図（`blueprint`、`judge_lab`、`yt_pitch_context`、`yt_algo_discovery`、`geo_marketing` 等）を構築します。
- **`/youtube-prd` 親ハブルーター**: `/youtube-prd` と自然文を入力するだけで、`[1] 単一16:9動画制作`、`[2] /youtube-prd-channel（4カ国急成長チャンネル100問OX分析）`、`[3] /youtube-prd-checklist（6感覚＆汎用8審査員40問OX面白さ検証）` を自動判別、または `/grill-me` の番号付き質問で案内します。
- **`/program-maker`（1st〜9th）+ `pioneer-sec-audit`**: 実戦ゲーム開発時は `Cartea` の `role=blueprint` 本地図のみを読み込み、9段階のレッドチーム・セキュリティゲートを通過して純粋Rustで構築します。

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

- **本リポジトリ収録の全コード・純粋Rustエンジン3種（`pioneer-sec-audit`, `cartea`, `episode-lab-rust`）・独自スキル22種**: **[MIT License](LICENSE)** (`Copyright (c) 2026 nators-app`)
- **外部参照スキル4種（本リポジトリにはソース非同梱・`-WithExternal` 実行時に未導入項目のみ公式GitHubから自動取得）**:
  - `/reverse-engineer-anything`: https://github.com/morluto/rea (`MIT`)
  - `/humanizer`: https://github.com/blader/humanizer (`MIT`, Siqi Chen)
  - `/rea-video`: https://github.com/JuneYaooo/rea-video (`Apache-2.0`, JuneYaooo)
  - `/unslop`: https://github.com/heydamir/unslop (`CC-BY-4.0`, Damir Sokolovsky `@heydamir`)
