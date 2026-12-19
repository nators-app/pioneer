# Pioneer: 純粋Rust 9段階セキュリティ優先開発 & ゲーム設計コンテキストマップ・スイート

**言語切替**: [English](README.md) | [한국어](README.ko.md) | **日本語**

[![License: MIT](https://img.shields.io/badge/License-MIT-1E7A56.svg)](LICENSE)
[![Language: Pure Rust](https://img.shields.io/badge/Engine-Pure_Rust_Stdlib-1F1B16.svg)](scanner/Cargo.toml)
[![Context Map: Graphify v0.0.4](https://img.shields.io/badge/Context_Map-gamebook--graphify_v0.0.4-0D9488.svg)](gamebook-graphify/engine_rust/Cargo.toml)

**Pioneer** は、**Antigravity (Gemini)**、**Claude Code**、**OpenAI Codex / GPT** 向けに構築された **100% ファーストパーティ MITライセンス** のAIエージェント・スキルスイートおよび外部クレート依存ゼロ（標準ライブラリのみ）の **純粋Rust (Pure Rust)** ツールチェーンです。

ライセンスの純粋性を保つため、**本リポジトリ内には独自開発のMITコードとスキルのみを収録**しています。新しいPCへ環境構築する際は、同梱の [`AI_SETUP_GUIDE.md`](AI_SETUP_GUIDE.md) またはインストールスクリプトを実行することで、外部参照スキル4種についても **既存インストールの有無を自動判定し、重複をスキップしながら不足分のみを公式GitHubから一括導入** できます。

---

## 1. スキルツリー全体像とライセンス構成

```text
[最上位実行制御]
 ├─ /grill-me   (着手前の設計監査・代替案と推奨理由の明示インタビュー)
 └─ /goal       (コンパイル・セキュリティ監査・ブラウザ検証通過まで自律完遂)
      │
      ├──► [軸 A: 動画教材化・定量DB蓄積] /youtube-book                     [独自開発 · MIT]
      │      ├─ フォーマット・文章品質継承
      │      │   ├─ /youtube-ui-pro                                         [独自開発 · MIT]
      │      │   ├─ /unslop          (外部参照: github.com/heydamir/unslop) [公式 · CC-BY-4.0]
      │      │   └─ /humanizer       (外部参照: github.com/blader/humanizer)[公式 · MIT]
      │      ├─ ドキュメント設計継承
      │      │   └─ /youtube-prd (+ intake / cast-world / story-cut / audit)[独自開発 · MIT]
      │      ├─ リバースエンジニアリング解析群
      │      │   ├─ /reverse-engineer-anything (github.com/morluto/rea)     [公式 · MIT]
      │      │   ├─ /rea-video       (github.com/JuneYaooo/rea-video)       [公式 · Apache-2.0]
      │      │   └─ /website-rea-reverse-engineer                           [独自開発 · MIT]
      │      └─ 定量スキーマ蓄積 ──► gamebook-graphify (純粋Rust v0.0.4)    [独自開発 · MIT]
      │
      └──► [軸 B: 純粋Rust 9段階セキュリティ開発] /program-maker            [独自開発 · MIT]
             ├─ コンテキスト分離原則: 実開発時は Graphify マップのみを参照し人間用教材は読まない
             ├─ 第1段階: /program-1st-personal   (秘密鍵・.env・静的ホスティング一括奪取封鎖)
             ├─ 第2段階: /program-2nd-database   (純粋Rust DBスキーマ固定・最小権限分離)
             ├─ 第3段階: /program-3rd-backend    (純粋Rust バックエンド再構築・SQLi/IDOR防御)
             ├─ 第4段階: /program-4th-frontend   (フロント・バックエンド通信結束・漏洩遮断)
             ├─ 第5段階: /program-5th-uiux       (脱AI UIデザイン・XSS/CSRF/アップロード防御)
             ├─ 第6段階: /program-6th-mcp        (Claude/Gemini/GPT CLI & stdio MCPサンドボックス)
             ├─ 第7段階: /program-7th-security   (127.0.0.1 隔離レッドチーム侵入テスト)
             ├─ 第8段階: /program-8th-github     (ユーザー承認ゲート・Git全履歴シークレット検査)
             ├─ 第9段階: /program-9th-update     (機能追加時の再進入ルーティング規約生成)
             └─ 内蔵 純粋Rust セキュリティ監査器: pioneer-sec-audit         [独自開発 · MIT]
```

---

## 2. 2セッション分離アーキテクチャ（人間用電子書籍 vs エージェント用コンテキストマップ）

1. **学習・データ蓄積セッション (`/youtube-book`)**:
   - 技術・ゲーム開発動画を分解し、人間が学習するためのインタラクティブ教材（HTML/MD）を生成しつつ、定量スキーマとルールのみを独立プログラム **`gamebook-graphify`** に継続蓄積します。
2. **本番ゲーム・アプリ開発セッション (`/program-maker` + `gamebook-graphify`)**:
   - 開発セッションのエージェントは人間用の長문教材を一切読まず、**`gamebook-graphify` のコンテキストマップ (`graph.latest.json`) のみを参照**します（コンテキスト汚染ゼロ）。
   - コンテキストマップから対象ゲームに必要なスキーマと `OX` チェックリスト（第1・2階層のDB確定前に第4階層のグラフィック先行を警告する `FOUNDATION_LOCK` 付き）を抽出し、9段階の純粋Rustセキュリティゲートを通して実装を完了させます。

---

## 3. 同梱の純粋Rustエンジン（外部クレート依存ゼロ）

1. **`pioneer-sec-audit`** (`scanner/`): APIキーのハードコード、OSアカウント名を含むパス漏洩、`.gitignore` 漏れ、Git全コミット履歴 (`--git-history`) を高速検査する純粋Rustスキャナおよび `stdio` MCPサーバー。
2. **`gamebook-graphify` (`v0.0.4`)** (`gamebook-graphify/`):
   - **フォルダ名非依存・100%相対パス自動認識**: フォルダ名を `../catagorism` 等に自由に変更しても、データソースを別フォルダ (`--source`) に分離しても、`graphify.anchor.json` と内蔵 `./_builtin_sources/` により再設定不要で動作します。
   - **ワンクリック GUI スタジオ (`0% -> 100% -> 構築完了`)**: `gamebook-graphify gui`（Windowsでは `00_지도구축_스튜디오_실행.cmd` ダブルクリック）で専用GUIウィンドウが起動し、外部追加ファイルを自動収集して進捗率 (`%`) と `構築完了 (100%)` をリアルタイム表示します。
3. **`episode-lab-rust` (`v0.0.2`)** (`templates/gamebook_v0_0_02/`): 6大ゲーム企画エージェントSPEC（リードDAG循環検出、システム `TBD` 変数スタブ照合、ステージ難易度曲線検証、シード固定1,000回戦闘バランスシミュレータ）の純粋Rust検証器。

---

## 4. 新しいPCでのAIワンプロンプト自動セットアップ（重複インストール自動防止）

新しいPCで Claude Code、Antigravity、Codex などのAIエージェントに以下の1文を渡すだけでセットアップが完了します。
> `「https://github.com/nators-app/pioneer をクローンし、AI_SETUP_GUIDE.md の手順に従って独自MITスキル・純粋Rustエンジンおよび外部参照スキル4種をグローバル導入してください（既にインストール済みのスキルは重複導入せずスキップすること）。」`

ターミナルから直接実行する場合:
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

## 5. ライセンスと外部スキル出典

- **本リポジトリ内の全コードおよび独自スキル18種 (`pioneer-sec-audit`, `gamebook-graphify` 含む)**: **[MIT License](LICENSE)** (`Copyright (c) 2026 nators-app`)
- **外部参照スキル4種（本リポジトリにはソース非同梱・`-WithExternal` 指定時に未導入分のみ公式リポジトリから自動取得）**:
  - `/reverse-engineer-anything`: https://github.com/morluto/rea (`MIT`)
  - `/humanizer`: https://github.com/blader/humanizer (`MIT`, Siqi Chen)
  - `/rea-video`: https://github.com/JuneYaooo/rea-video (`Apache-2.0`, JuneYaooo)
  - `/unslop`: https://github.com/heydamir/unslop (`CC-BY-4.0`, Damir Sokolovsky `@heydamir`)
