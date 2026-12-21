# Pioneer: Rust 9段階セキュリティ開発スキル & Cartea 知識マップツール集

言語選択: [English](README.md) | [한국어](README.ko.md) | **日本語** | [Deutsch](README.de.md)

[![License: MIT](https://img.shields.io/badge/License-MIT-1E7A56.svg)](LICENSE)
[![Language: Pure Rust](https://img.shields.io/badge/Engine-Pure_Rust_Stdlib-1F1B16.svg)](scanner/Cargo.toml)
[![Context Map: Cartea v0.2.0](https://img.shields.io/badge/Context_Map-Cartea_v0.2.0_(Independent_Pure_Rust)-0D9488.svg)](cartea/engine_rust/Cargo.toml)

Pioneer（パイオニア）は、Antigravity（Gemini）、Claude Code、OpenAI Codex / GPT で共通して使える AI 作業スキル 31 種と Rust 製開発ツールのセットです。航海にたとえるなら、`Pioneer` は船、中核本体の `Cartea`（カルテア）は中心で進む道を示す海図（知識マップエンジン）、そして 31 種のスキルはそのマップを見て企画・セキュリティ・開発・音楽制作・教材制作を分担するクルー（乗組員）です。すべてのスキルとコードは独自に開発して MIT ライセンスで公開しており、同梱の Rust プログラムは外部ライブラリを一切使わず標準機能（`stdlib`）だけで作られています。

## 1. Cartea（カルテア）とは何か・なぜ必要なのか

AI と一緒にゲームやプログラムを作っていると、企画書、キャラクター設定、アイテムの数値表、講義メモ、アイデアの走り書きなどのファイルが数十個から数百個に増えていきます。整理されていないフォルダをそのまま AI に読ませると、次の 3 つの問題がよく起きます。

1. AI が一度に読める文字数（トークン）には上限があるため、インベントリのコードを 1 カ所直すだけでも関係ない数百個のファイルを毎回読み込んでしまい、動作が遅くなり利用枠もすぐに消費されます。
2. ファイルが増えるほど、AI が関連するルールを見落とします。たとえばアイテムの価格表を直したのに、その表を参照しているショップ画面やクエスト報酬のコードを直し忘れてバグになります。
3. まだ試作段階のアイデアメモや YouTube 講義の要約を、確定したゲーム設計書と同じフォルダに混ぜておくと、AI が実験メモを本番ルールと勘違いして見当違いのコードを書いてしまいます。

`Cartea`（カルテア、ルーマニア語で「本」の意味）はこうした問題を防ぐために、パソコン内のたくさんのドキュメントが互いにどうつながっているかを、地下鉄の路線図のように 1 枚のマップに整理するプログラムです。

### Cartea を使うメリット

- AI が数百個のファイルを最初から全部探す代わりに、まず `Cartea` のマップファイルを確認し、今の作業に関係あるドキュメントとルールだけを選んで読み込みます。
- あるデータを変更するとき、そこにつながっている他のファイルや機能を芋づる式にたどって見つけられるため（影響範囲の追跡）、修正漏れが減ります。
- プログラミング経験が少ない人が AI でゲームを作ると、データの土台を作る前に見た目やグラフィックから作り始めて破綻しがちです。`Cartea` は基礎の企画やデータ設計が先に埋まっているかを確認し、開発の順番が崩れないよう支えます。
- 「本番のゲーム設計マップ」「面白さ審査の実験マップ」「講義ノート用マップ」のように、テーマごとにフォルダを完全に分けて別々のマップとして管理します。実験中のメモが本番開発に混ざったり、AI が作者に断りなく既存の企画を勝手に削ったりする事故（`No Silent Veto`・3 段階の権限レベル）を防ぎます。
- Python や Node.js などの実行環境を別途インストールする必要がない単一の実行ファイルです。インターネット接続なしで自分のパソコン内だけで動くため、企画書が外部サーバーに送信されることもありません。

### パソコンでの実際の使い方（3 通り）

1. Web ブラウザ画面（WebUI）で直接見る: マップフォルダ内の `_Cartea_run.bat` をダブルクリックすると（macOS / Linux では `_Cartea_run.sh`）、自分のパソコンからだけ開けるローカル Web 画面が立ち上がります。ドキュメント同士が点（ノード）と線（リンク）でつながった図を目で確認でき、新しい資料が増えたときに画面の再構築ボタンを押すと、進捗（`%`）を表示しながらマップを最新状態に更新できます。ローカルサーバーを起動せず保存済みの画面だけ見たいときは `index.latest.html` を直接開きます。
2. AI コーディングツールがバックグラウンドで自動的に読む: Gemini や Claude に `/program-maker` で開発を任せたり、`/youtube-book` で動画教材を作らせたりすると、AI がターミナルコマンド（CLI）や MCP 接続を通じて `Cartea` のマップを自動で参照します。「どのフォルダの何番のファイルを読んで」と人間が毎回指示しなくても、AI がマップから関連ルールを探して作業します。
3. 他のプログラムの解析エンジンとして組み込む: 画面や Web サーバー機能なしでマップの JSON データだけを素早く出力したいときは、単独バージョンの `cartea-standalone` を使います。ドキュメントが入ったフォルダを 1 つ指定して実行すると、中のファイルを読み取ってマップファイル（`cartea.map.json`）だけを作成し、すぐに終了します。

> [!IMPORTANT]
> **Python 版 `graphify` で上書きしないでください**
> オープンソースには、コードや文書のつながりをグラフにまとめる Python ツールとして [Graphify](https://github.com/Graphify-Labs/graphify)（MIT ライセンス）があります。`Cartea` はそのアイデアから着想を得て、私たちのゲーム企画・教材制作フローに合わせて Rust の標準機能（`stdlib`）だけで最初から新しく作った別のプログラムであり、Graphify のコードは 1 行も含まれていません。
> AI やユーザーが名前を混同して `Cartea` を削除し、Python 版の `graphify` を代わりに入れてしまうと、`/program-maker` や `/youtube-book` のマップ連携が動かなくなりますのでそのまま残してください。

## 2. 全体スキル構成（独自制作 31 種 + 外部オープンソース 4 種）

```text
[基本の進行ルール]
 ├─ /grill-me   (作業前の抜け漏れチェック · 選択肢ごとにおすすめ理由をわかりやすく説明して質問)
 └─ /goal       (ビルド · セキュリティ検査 · ブラウザ画面確認まで途中で止まらず実行)
      │
      ├──► [軸 A: YouTube 動画の教材化 · テーマ別知識マップ管理]
      │      ├─ /youtube-book                 (動画 1 本 -> 表示切替スイッチ付き HTML 教材 + 企画文書 4 種を作成) [独自制作 · MIT]
      │      ├─ /youtube-book-Cartea          (未反映の分析資料をまとめてテーマ別マップへ一括反映)                [独自制作 · MIT]
      │      ├─ /Cartea                       (テーマ別にフォルダを分けて混ざらないよう管理する Rust 知識マップ)  [独自制作 · MIT]
      │      ├─ 画面デザイン · 文章の手直し（AI 特有のクセを除去）
      │      │   ├─ /youtube-ui-pro           (YouTube 図解カード · 画面レイアウト整理)                           [独自制作 · MIT]
      │      │   ├─ /unslop                   (外部オープンソース: github.com/heydamir/unslop)                    [CC-BY-4.0]
      │      │   └─ /humanizer                (外部オープンソース: github.com/blader/humanizer)                   [MIT]
      │      ├─ YouTube 企画の統合コマンド
      │      │   └─ /youtube-prd              (普段の言葉で書くと 1・2・3 の最適な作業を自動実行または質問)       [独自制作 · MIT]
      │      │       ├─ [1] YouTube 16:9 横長動画 1 本の企画 (+ intake / cast-world / story-cut / global-audit)   [独自制作 · MIT]
      │      │       ├─ [2] /youtube-prd-channel   (4 カ国急成長チャンネル分析 & 100 問 OX チェックリスト)        [独自制作 · MIT]
      │      │       └─ [3] /youtube-prd-checklist (6 つのヒット感覚 & 8 人の審査員による 40 問 OX 面白さ評価)    [独自制作 · MIT]
      │      └─ リバースエンジニアリング（既存の動画 · Web ページ · プログラムの構造分析）
      │          ├─ /reverse-engineer-anything (外部オープンソース: github.com/morluto/rea)                       [MIT]
      │          ├─ /rea-video                 (外部オープンソース: github.com/JuneYaooo/rea-video)               [Apache-2.0]
      │          └─ /website-rea-reverse-engineer (Web ページのレイアウト · コード構造の逆分析)                   [独自制作 · MIT]
      │
      ├──► [軸 B: Rust 9 段階セキュリティ重視のプログラム開発] /program-maker                                     [独自制作 · MIT]
      │      ├─ フォルダ分離ルール: 本番のゲーム開発時は Cartea のゲーム設計マップ (role=blueprint) のみを読み、人間用教材や審査実験マップは混ぜて読まない
      │      ├─ 第 1 段階〜第 9 段階: /program-1st-personal 〜 /program-9th-update                                [独自制作 · MIT]
      │      └─ 内蔵セキュリティ検査ツール: pioneer-sec-audit                                                     [独自制作 · MIT]
      │
      └──► [軸 C: リファレンス実測音楽制作 & 統合 HTML 電子書籍辞典ビルダー] /music-book                          [独自制作 · MIT]
             ├─ 試行錯誤を除いた 8 段階直行 & 段階別やり直しルーティング: /music-1st-analysis 〜 /music-8th-cartea [独自制作 · MIT]
             │   (1st-analysis -> 2nd-structure -> 3rd-material -> 4th-lyrics -> 5th-roughmix -> 6th-rebalance -> 7th-ebook -> 8th-cartea)
             └─ 経験記録の永続化: 実測した拍子・音数律・ステム比較・リバランス知見を物理隔離 Cartea 音楽マップに蓄積
```

## 3. 同梱 Rust プログラムの詳細スペック（外部ライブラリ 0 個 · 標準 `stdlib` のみ）

### 1) `cartea` バージョン 0.2.0 (`cartea/engine_rust/`)

Web ブラウザ画面（WebUI）、ターミナルコマンド（CLI）、AI 連携（MCP）のすべてに対応したメインの知識マップエンジンです。

- 指定したルートフォルダの外へ出る上位パス（`..`）へのアクセスを遮断し（`canonicalize` + `starts_with(allowed_root)`）、ブラウザの URL に `?dir=` や `?source=` で別フォルダを指定するリクエストも拒否します。
- Web 画面は自分のパソコン（`127.0.0.1`、`localhost`）からしか開けません。外部サイトがアドレスを偽装してローカルサーバーに侵入する攻撃（DNS リバインディング）を防ぐため、`Host` と `Origin` のアドレスおよびポート番号の一致を検査し、OS の乱数（`RandomState` + `SHA-256`）で作ったワンタイムセキュリティトークンを確認します。1 つの接続が止まっても全体がフリーズしないよう、接続ごとに読み取り制限時間（3 秒）を設けて個別に処理します。
- 生成されたマップファイル（`graph.latest.json`、`cartea.atlas.json`）内のすべての文書とノードに、内容の変更をすぐ検知できる固有の確認値（`SHA-256` ハッシュ値）を記録します。

### 2) `cartea-standalone` バージョン 0.2.0 (`cartea/standalone_cli/`)

通信コード（`std::net`）、Web サーバー（HTTP）、画面（GUI）機能をすべて省き、ターミナルコマンドだけで動くようにした単独バージョンです。指定したルートフォルダ 1 つ（例: `_Archive`）の中の文書だけを読み取り、文書番号（`sheet_no`）、変更確認用の `sha256` ハッシュ値、ノード（`nodes`: `sheet`/`section`/`term`）、検索用キーワード（`aliases`）、ノード間のつながり（`edges`）をまとめたマップファイル（`cartea.map.json`）を出力してすぐ終了します。

### 3) `pioneer-sec-audit` (`scanner/`) & `episode-lab-rust` (`templates/gamebook_v0_0_02/`)

`pioneer-sec-audit` は現在のコードと過去の Git コミット履歴全体を検査し、API の秘密鍵やパソコンのユーザー名が入ったファイルパスが誤って残っていないかを検出します。`episode-lab-rust` は 6 種類のゲーム企画仕様書（SPEC）の数値やデータ形式がルール通りかを自動チェックします。

## 4. 新しいパソコンへの一括インストール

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

## 5. ライセンスおよび外部オープンソース出典

このリポジトリに含まれるすべてのコード、Rust プログラム 4 種（`pioneer-sec-audit`、`cartea`、`cartea-standalone`、`episode-lab-rust`）、および独自制作スキル 31 種は [MIT ライセンス](LICENSE)（`Copyright (c) 2026 nators-app`）で公開しています。

以下の外部オープンソーススキル 4 種は、ライセンスをきれいに分離するためこのリポジトリ内にファイルを直接入れていません。インストール時に `-WithExternal`（または `--with-external`）を付けると、未導入のスキルだけが各公式リポジトリから自動ダウンロードされます。

- `/reverse-engineer-anything`: https://github.com/morluto/rea (`MIT`)
- `/humanizer`: https://github.com/blader/humanizer (`MIT`, Siqi Chen)
- `/rea-video`: https://github.com/JuneYaooo/rea-video (`Apache-2.0`, JuneYaooo)
- `/unslop`: https://github.com/heydamir/unslop (`CC-BY-4.0`, Damir Sokolovsky `@heydamir`)

**謝辞**: Cartea の構造は [Graphify](https://github.com/Graphify-Labs/graphify)（MIT ライセンス）から着想を得ています。Cartea は Rust で新しく作られた独立したプログラムであり、Graphify のコードは含まれていません。
