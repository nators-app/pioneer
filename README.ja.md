# Pioneer: Rust 9段階セキュリティ開発・Cartea v0.3.0 ニューロン・シナプス地図・37種の AI クルースキル集

言語選択: [English](README.md) | [한국어](README.ko.md) | **日本語** | [Deutsch](README.de.md)

[![License: MIT](https://img.shields.io/badge/License-MIT-1E7A56.svg)](LICENSE)
[![Language: Pure Rust](https://img.shields.io/badge/Engine-Pure_Rust_Stdlib-1F1B16.svg)](scanner/Cargo.toml)
[![Context Map: Cartea v0.3.0](https://img.shields.io/badge/Context_Map-Cartea_v0.3.0_(Neuron_Synapse_Pure_Rust)-0D9488.svg)](cartea/engine_rust/Cargo.toml)
[![Live Demo: GitHub Pages](https://img.shields.io/badge/Live_Demo-GitHub_Pages-B76E14.svg)](https://nators-app.github.io/pioneer/)

Pioneer（パイオニア）は、Antigravity（Gemini）、Claude Code、OpenAI Codex / GPT で共通して使える AI 作業スキル 37 種と Rust 製開発ツールのセットです。航海にたとえるなら、`Pioneer` は船、中核本体の `Cartea`（カルテア `v0.3.0`）は中心で進む道を示すニューロン・シナプス海図（知識マップエンジン）、そして 37 種のスキルはそのマップを見てセキュリティ開発、コミュニティ世論研究教材、YouTube 動画教材制作、リファレンス実測型の AI 音楽・電子書籍制作、韓国語技術文書の最終検収を分担するクルー（乗組員）です。すべてのスキルとコードは独自に開発して MIT ライセンスで公開しており、同梱の Rust プログラムは外部ライブラリを一切使わず標準機能（`stdlib`）だけで作られています。

## デモ資料およびライブ公開リンク（インストール不要でブラウザ体験）

- **ライブ Web デモ URL (GitHub Pages)**: https://nators-app.github.io/pioneer/
  - デモ 1 (`Cartea Studio` 知識マップ探索): https://nators-app.github.io/pioneer/cartea-studio.html
  - デモ 2 (5 階層・基礎先行型の OX 開発進捗ボード): https://nators-app.github.io/pioneer/ox-checklist.html
  - デモ 3 (`/youtube-book` 表示切替スイッチ付きインタラクティブ教材): https://nators-app.github.io/pioneer/dual-switch-book.html
- **主要プロジェクト文書**: [要件定義書 (PRD.md)](PRD.md) | [開発振り返り (retrospective.md)](retrospective.md) | [自動セットアップ手順 (AI_SETUP_GUIDE.md)](AI_SETUP_GUIDE.md) | [ニューロン・シナプス地図設計書](docs/CARTEA_PROGRAM_MAP_PARTITIONING_GUIDE.md) | [メインスキル引き継ぎガイド](docs/MAIN_SKILL_MAINTAINER_HANDOVER.md) | [実戦10大改善レポート](docs/PIONEER_IMPROVEMENT_REPORT_FROM_STRATAARK.md)

<img src="docs/assets/demo-cartea-studio.png" width="100%" alt="Cartea Studio 知識マップ画面">

## 1. Cartea（カルテア）とは何か・なぜ必要なのか

AI と一緒にゲーム、プログラム、教材、音楽プロジェクトを進めていると、企画書、キャラクター設定、アイテムの数値表、講義メモ、作曲テイク記録などのファイルが数十個から数百個に増えていきます。整理されていないフォルダをそのまま AI に読ませると、次の 3 つの問題がよく起きます。

1. AI が一度に読める文字数（トークン）には上限があるため、コードを 1 カ所直すだけでも関係ない数百個のファイルを毎回読み込んでしまい、動作が遅くなり利用枠もすぐに消費されます。
2. ファイルが増えるほど、AI が関連するルールを見落とします。たとえばアイテムの価格表を直したのに、その表を参照しているショップ画面やクエスト報酬のコードを直し忘れてバグになります。
3. まだ試作段階のアイデアメモや実験ログを、確定した設計書と同じフォルダに混ぜておくと、AI が実験メモを本番ルールと勘違いして見当違いの出力を作ってしまいます。

`Cartea`（カルテア、ルーマニア語で「本」の意味）はこうした問題を防ぐために、パソコン内のたくさんのドキュメントが互いにどうつながっているかを、地下鉄の路線図のように 1 枚のマップに整理するプログラムです。

### Cartea を使うメリット

- AI が数百個のファイルを最初から全部探す代わりに、まず `Cartea` のマップファイルを確認し、今の作業に関係あるドキュメントとルールだけを選んで読み込みます。
- あるデータを変更するとき、そこにつながっている他のファイルや機能を芋づる式にたどって見つけられるため（影響範囲・シナプス追跡）、修正漏れが減ります。
- プログラミング経験が少ない人が AI でゲームを作ると、データの土台を作る前に見た目やグラフィックから作り始めて破綻しがちです。`Cartea` は基礎の企画やデータ設計が先に埋まっているかを確認し、開発の順番が崩れないよう支えます。
- 「共通スパイン・独立機能モジュール（`s-*`, `m-*`）」「コミュニティ観察・実験室（`q-02`, `q-03`）」「外部解析封印庫（`q-01`）」のようにテーマごとにフォルダを完全に分けて別々のマップとして管理します。血液脳関門（`BBB`）のように実験メモの逆流汚染を防ぎ、AI が作者に断りなく既存の企画を勝手に削る事故（`No Silent Veto`）も防ぎます。
- Python や Node.js などの実行環境を別途インストールする必要がない単一の実行ファイルです。インターネット接続なしで自分のパソコン内だけで動くため、企画書が外部サーバーに送信されることもありません。

### パソコンでの実際の使い方（3 通り）

1. Web ブラウザ画面（WebUI）で直接見る: マップフォルダ内の `_Cartea_run.bat` をダブルクリックすると（macOS / Linux では `_Cartea_run.sh`）、自分のパソコンからだけ開けるローカル Web 画面が立ち上がります。ドキュメント同士が点（ノード）と線（リンク）でつながった図を目で確認でき、新しい資料が増えたときに画面の再構築ボタンを押すと、進捗（`%`）を表示しながらマップを最新状態に更新できます。ローカルサーバーを起動せず保存済みの画面だけ見たいときは `index.latest.html` を直接開きます。
2. AI コーディングツールがバックグラウンドで自動的に読む: Gemini や Claude に `/program-maker`、`/program-book`、`/social-book`、`/youtube-book`、`/music-book` を実行させると、AI がターミナルコマンド（CLI）や MCP 接続を通じて `Cartea` のマップを自動で参照します。
3. 他のプログラムの解析エンジンとして組み込む: 画面や Web サーバー機能なしでマップの JSON データだけを素早く出力したいときは、単独バージョンの `cartea-standalone` を使います。ドキュメントが入ったフォルダを 1 つ指定して実行すると、中のファイルを読み取ってマップファイル（`cartea.map.json`）だけを作成し、すぐに終了します。

> [!IMPORTANT]
> **Python 版 `graphify` で上書きしないでください**
> オープンソースには、コードや文書のつながりをグラフにまとめる Python ツールとして [Graphify](https://github.com/Graphify-Labs/graphify)（MIT ライセンス）があります。`Cartea` はそのアイデアから着想を得て、私たちのゲーム企画・動画教材・音楽電子書籍フローに合わせて Rust の標準機能（`stdlib`）だけで最初から新しく作った別のプログラムであり、Graphify のコードは 1 行も含まれていません。
> AI やユーザーが名前を混同して `Cartea` を削除し、Python 版の `graphify` を代わりに入れてしまうと、`/program-maker`、`/youtube-book`、`/music-book` のマップ連携が動かなくなりますのでそのまま残してください。

## 2. 全体クルースキル構成（独自制作 37 種 + 外部オープンソース 4 種）

```text
[基本の進行ルール & 最終文章ゲート]
 ├─ /grill-me          (作業前の抜け漏れチェック · 選択肢ごとにおすすめ理由をわかりやすく説明して質問)
 ├─ /goal              (ビルド · セキュリティ検査 · ブラウザ画面確認まで途中で止まらず実行)
 └─ /korean-tech-prose (教材・文書公開前の韓国語正書法およびIT外来語原形保持の最終検収)                    [独自制作 · MIT]
      │
      ├──► [中核本体: ニューロン・シナプス多層フォルダ分離の知識マップエンジン]
      │      └─ /Cartea                       (v0.3.0: シナプス影響追跡 · 血液脳関門 BBB 汚染隔離エンジン) [独自制作 · MIT]
      │
      ├──► [軸 A: YouTube 動画の教材化 · チャンネル分析 · 面白さ検証 (11 種)]
      │      ├─ /youtube-book                 (動画 1 本 -> 表示切替スイッチ付き HTML 教材 + 企画文書 4 種)[独自制作 · MIT]
      │      ├─ /youtube-book-Cartea          (未反映の講義・動向資料をまとめてテーマ別マップへ一括反映)   [独自制作 · MIT]
      │      ├─ 画面デザイン · 文章の手直し（AI 特有のクセを除去）
      │      │   ├─ /youtube-ui-pro           (YouTube 図解カード · 画面レイアウト整理)                    [独自制作 · MIT]
      │      │   ├─ /unslop                   (外部オープンソース: github.com/heydamir/unslop)             [CC-BY-4.0]
      │      │   └─ /humanizer                (外部オープンソース: github.com/blader/humanizer)            [MIT]
      │      ├─ YouTube 企画の統合コマンド
      │      │   └─ /youtube-prd              (普段の言葉で書くと 1・2・3 の最適な作業を自動実行または質問)[独自制作 · MIT]
      │      │       ├─ [1] YouTube 16:9 横長動画 1 本の企画 (+ intake / cast-world / story-cut / audit)   [独自制作 · MIT]
      │      │       ├─ [2] /youtube-prd-channel   (4 カ国急成長チャンネル分析 & 100 問 OX チェックリスト) [独自制作 · MIT]
      │      │       └─ [3] /youtube-prd-checklist (6 つのヒット感覚 & 8 人の審査員による 40 問 OX 評価)   [独自制作 · MIT]
      │      └─ リバースエンジニアリング（既存の動画 · Web ページ · プログラムの構造分析）
      │          ├─ /reverse-engineer-anything (外部オープンソース: github.com/morluto/rea)                [MIT]
      │          ├─ /rea-video                 (外部オープンソース: github.com/JuneYaooo/rea-video)        [Apache-2.0]
      │          └─ /website-rea-reverse-engineer (Web ページのレイアウト · コード構造の逆分析)            [独自制作 · MIT]
      │
      ├──► [軸 B: リファレンス実測型 AI 音楽制作 · 3 部構成 HTML 電子書籍 · 音楽マップ (10 種)]
      │      ├─ /music-book                   (原曲実測 -> Suno 完成曲 v1.0.00 + 3 部構成 HTML 電子書籍)   [独自制作 · MIT]
      │      ├─ /music-book-Cartea            (過去の作曲テイク・9 種ステム計測・音数律メモを一括マップ化) [独自制作 · MIT]
      │      └─ 第 1〜第 8 段階の順次実行および部分修正時の再進入ルーティング
      │          ├─ 第 1〜4 段階: /music-1st-analysis · /music-2nd-structure · /music-3rd-material · /music-4th-lyrics [独自制作 · MIT]
      │          └─ 第 5〜8 段階: /music-5th-roughmix · /music-6th-rebalance · /music-7th-ebook · /music-8th-cartea    [独自制作 · MIT]
      │
      ├──► [軸 C: Rust 9 段階セキュリティ開発 & アーキテクチャ教材・シナプスマップ (12 種)]
      │      ├─ /program-maker                (各段階でセキュリティ検査を通過してから次へ進む開発統括)     [独自制作 · MIT]
      │      ├─ /program-book                 (確定スパイン s-*・モジュール m-* 連動の 3 部構成開発教材)   [独自制作 · MIT]
      │      ├─ /program-book-Cartea          (開発文書を汚染隔離 q-* と機能モジュール m-* 地図へ一括分割) [独自制作 · MIT]
      │      ├─ 第 1 段階〜第 9 段階: /program-1st-personal 〜 /program-9th-update                         [独自制作 · MIT]
      │      └─ 内蔵セキュリティ検査ツール: pioneer-sec-audit                                              [独自制作 · MIT]
      │
      └──► [軸 D: コミュニティ世論研究教材 & 単方向観察シナプスマップ (2 種)]
             ├─ /social-book                  (コミュニティ反応実測 -> 匿名データセット + 3 部構成研究教材)[独自制作 · MIT]
             └─ /social-book-Cartea           (未反映の世論・比較ノートを q-02 観察シナプス地図へ一括編入) [独自制作 · MIT]
```

## 3. リポジトリ構成および `Cartea v0.3.0` ニューロン・シナプスフォルダ配置

```text
pioneer/
 ├─ PRD.md                         # 製品要件定義書（標準10項目：背景・KPI・セキュリティ・検証計画）
 ├─ retrospective.md               # 開発振り返り記録（バイブコーディングの失敗克服・セキュリティ改修・バイアス補正）
 ├─ README.md / .ko / .ja / .de.md # 4言語ドキュメント（デモ画面およびライブ公開リンクを含む）
 ├─ AI_SETUP_GUIDE.md              # 新PC構築時のAIエージェント向け重複防止セットアップガイド
 ├─ install.ps1 / install.sh       # Windows・macOS・Linux 一括インストールスクリプト
 ├─ cartea/                        # 中核本体：Rust製ニューロン・シナプス知識マップエンジン（外部ライブラリ0個）
 │   ├─ engine_rust/               # WebUIスタジオ・CLI(synapse-trace)・MCP統合エンジン (cartea v0.3.0)
 │   └─ standalone_cli/            # 通信・画面なしのターミナル専用単独バージョン (cartea-standalone v0.2.0)
 ├─ scanner/                       # Git全履歴の秘密鍵・OSユーザー名パス検査ツール (pioneer-sec-audit v0.2.0)
 ├─ skills/                        # 37種の独自制作MITクルースキル
 │   ├─ cartea/                    # ニューロン・シナプスマップ照会・構築・BBB隔離スキル (1種)
 │   ├─ korean-tech-prose/         # 韓国語正書法およびIT外来語原形保持の最終検収スキル (1種)
 │   ├─ social-book · social-book-cartea/   # コミュニティ研究教材 & q-02観察マップ一括構築 (2種)
 │   ├─ program-book · program-book-cartea/ # アーキテクチャ教材 & モジュール/隔離マップ一括分割 (2種)
 │   ├─ youtube-book* · youtube-*  # 動画教材化・一括マップ収集(/youtube-book-Cartea)・企画/審査スキル (10種)
 │   ├─ website-rea-reverse-engineer/ # Webページ構造の逆分析スキル (1種)
 │   ├─ music-book* · music-1st~8th/  # リファレンス実測作曲・電子書籍・一括音楽マップ化(/music-book-Cartea) (10種)
 │   └─ program-maker · program-1st~9th/ # Rust 9段階セキュリティ開発スキルセット (10種)
 ├─ templates/                     # 4大企画文書テンプレート・6企画SPEC検証Rustコード・MCP設定
 ├─ docs/                          # ライブデモハブ・シナプス分割設計書・メンテナ引き継ぎ文書
 └─ .github/workflows/security.yml # プッシュ時に全Rustテストと秘密鍵履歴スキャンを自動実行するCI
```

### プロジェクト別 `Cartea v0.3.0` ニューロン・シナプス配置例

```text
<PROJECT_CODING_ROOT>/
 ├─ cartea_synapse_atlas/
 │   ├─ cartea.atlas.json                 # [上位神経網目次] 全マップハッシュ + synapse_graph(excite/observe) + sealed_count
 │   ├─ s-00-spine-contracts/             # [共通スパイン · open · LOCKED_SPEC] 憲章・共通ID・STRICT DBスキーマ契約
 │   ├─ s-01-cleanroom-spec/              # [精製仕様 · open · LOCKED_SPEC] 中立用語化された数式仕様および承認済み昇格項目
 │   ├─ m-01..m-09-<independent_module>/  # [独立機能モジュール · open · LOCKED_SPEC] 時計・人物・弾道・分隊・地下・飛行船・ModSDK・UI・MCP
 │   ├─ q-01-external-rea-stub/           # [汚染隔離スタブ · bbb_sealed] 開発セッションからの参照遮断（原文は開発ルート外の金庫へ分離）
 │   ├─ q-02-social-community-trend-lab/  # [観察隔離ラボ · gated_observation · OBSERVATION] コミュニティ教材(book_links.json連動)
 │   └─ q-03-balance-tuning-lab/          # [実験隔離ラボ · gated_observation · EXPERIMENTAL] バランス・AI重み実験（逆流汚染遮断）
 └─ 03_community_research_book/
     ├─ 00_research_textbook_V.0.1.00.html # data-cartea-node / data-cartea-sha でノードと1:1接続された3部構成教材
     └─ 02_dataset_and_links/book_links.json
```

## 4. 同梱 Rust プログラムの詳細スペック（外部ライブラリ 0 個 · 標準 `stdlib` のみ）

### 1) `cartea` バージョン 0.3.0 (`cartea/engine_rust/`)

Web ブラウザ画面（WebUI）、ターミナルコマンド（CLI）、AI 連携（MCP）のすべてに対応したメインのニューロン・シナプス知識マップエンジンです。

- **ニューロン・シナプス影響追跡 & 血液脳関門（`BBB`）隔離 (`v0.3.0`)**: プロジェクトを 10 から 14 個以上の小さなマップに分割しても、`cartea.anchor.json`（`cartea-anchor-v3`）の `provides` / `consumes` シナプス端子を通じて `cartea synapse-trace <マップID|契約ID>` で `1` 段階の直接影響（`direct`）と `2` 段階以上の連鎖影響（`possible`）を即座に特定します。封印庫（`bbb_sealed`）と単方向観察ラボ（`gated_observation`）によりコア設計への逆流汚染を遮断します。
- **一般ドキュメント・講義フォルダの即時グラフ可視化 (`v0.2.1`)**: ゲーム用スキーマがない通常の Markdown（`.md`）・ノート（`.ipynb`）・コードフォルダでも、`cartea build-generic --source . --dir ./cartea_map --title "マップ名"`（または `cartea gui`）を実行するだけで、`cartea.map.json` と同時にダークキャンバスのノード・リンク図 **`index.latest.html`（`Cartea Studio`）** と `_Cartea_run.bat` を自動出力します。
- 指定したルートフォルダの外へ出る上位パス（`..`）へのアクセスを遮断し（`canonicalize` + `starts_with(allowed_root)`）、ブラウザの URL に `?dir=` や `?source=` で別フォルダを指定するリクエストも拒否します。
- Web 画面は自分のパソコン（`127.0.0.1`、`localhost`）からしか開けません。DNS リバインディングを防ぐため、`Host` と `Origin` のアドレスおよびポート番号の一致を検査し、OS の乱数（`RandomState` + `SHA-256`）で作ったワンタイムセキュリティトークンを確認します。接続ごとに読み取り制限時間（3 秒）を設けて個別に処理します。
- 生成されたマップファイル（`graph.latest.json`、`cartea.atlas.json`）内のすべての文書とノードに、内容の変更をすぐ検知できる固有の確認値（`SHA-256` ハッシュ値）を記録します。

### 2) `cartea-standalone` バージョン 0.2.0 (`cartea/standalone_cli/`)

通信コード（`std::net`）、Web サーバー（HTTP）、画面（GUI）機能をすべて省き、ターミナルコマンドだけで動くようにした単独バージョンです。指定したルートフォルダ 1 つ（例: `_Archive`）の中の文書だけを読み取り、文書番号（`sheet_no`）、変更確認用の `sha256` ハッシュ値、ノード（`nodes`: `sheet`/`section`/`term`）、検索用キーワード（`aliases`）、ノード間のつながり（`edges`）をまとめたマップファイル（`cartea.map.json`）を出力してすぐ終了します。

### 3) `pioneer-sec-audit` バージョン 0.2.0 (`scanner/`) & `episode-lab-rust` (`templates/gamebook_v0_0_02/`)

`pioneer-sec-audit` は現在のコードと過去の Git コミット履歴全体を検査し、API の秘密鍵やパソコンのユーザー名が入ったファイルパス、非 UTF-8 バイナリ混入を検出します。`episode-lab-rust` は 6 種類のゲーム企画仕様書（SPEC）の数値やデータ形式がルール通りかを自動チェックします。

## 5. 新しいパソコンへの一括インストールとライセンス出典

ターミナルに以下のコマンドを入力するか、AI コーディングツールにこのリポジトリの URL を渡してセットアップを依頼してください。すでにインストール済みの外部スキルは自動でスキップし、まだ入っていない項目だけを選んで導入します。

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

### ライセンスおよび外部オープンソース出典

このリポジトリに含まれるすべてのコード、Rust プログラム 4 種（`pioneer-sec-audit`、`cartea`、`cartea-standalone`、`episode-lab-rust`）、および独自制作スキル 37 種は [MIT ライセンス](LICENSE)（`Copyright (c) 2026 nators-app`）で公開しています。

以下の外部オープンソーススキル 4 種は、ライセンスをきれいに分離するためこのリポジトリ内にファイルを直接入れていません。インストール時に `-WithExternal`（または `--with-external`）を付けると、未導入のスキルだけが各公式リポジトリから自動ダウンロードされます。

- `/reverse-engineer-anything`: https://github.com/morluto/rea (`MIT`)
- `/humanizer`: https://github.com/blader/humanizer (`MIT`, Siqi Chen)
- `/rea-video`: https://github.com/JuneYaooo/rea-video (`Apache-2.0`, JuneYaooo)
- `/unslop`: https://github.com/heydamir/unslop (`CC-BY-4.0`, Damir Sokolovsky `@heydamir`)

**謝辞**: Cartea の構造は [Graphify](https://github.com/Graphify-Labs/graphify)（MIT ライセンス）から着想を得ています。Cartea は Rust で新しく作られた独立したプログラムであり、Graphify のコードは含まれていません。
