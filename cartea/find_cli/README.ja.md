# cartea-find: Cartea マップ用セキュリティ強化検索エンジン

[English](README.md) · [한국어](README.ko.md) · 日本語 · [Deutsch](README.de.md)

`cartea-find` は Cartea が生成したマップ (`cartea.map.json`) を読み取り、キーワードの束を渡すと AI を呼び出さずに **文書 · セクション · 開始〜終了行番号 · 隣接セクション** をスコア順に返す決定論的検索エンジンです。アダプター契約 **`cartea-find/adapter-1`** に準拠しています。

- Rust 標準ライブラリのみ (`0` 外部クレート) · `#![forbid(unsafe_code)]`
- ネットワーク通信なし · ファイル書き込みなし · 外部 AI 呼び出しなし
- 4層検索セキュリティ (`cartea-sec/1`): ルート外パスや Windows 予約デバイス名 (`CON`, `NUL` 等)、機密ファイル (`.env*`, `*.pem` 等)、`bbb_sealed` 封印フォルダの遮断、インデックス前の API キー・個人情報・OS ユーザーパス秘匿化、間接プロンプトインジェクション無害化、`--sec-selftest` 自己診断を備えています。

## 使い方

```bash
cartea-find --root <フォルダ> "返金規定 | インベントリ重量"
cartea-find --root <フォルダ> --open "docs/policy.md:42-67"
cartea-find --docs bundle.jsonl --map cartea.map.json --json "質問"
cartea-find --sec-selftest
```

主なオプション: `--top` (既定 5) · `--near` (既定 2) · `--show pointer|lines|full` (既定 pointer) · `--budget` (既定 20000 文字) · `--guard mark|strict` · `--deny <file>` · `--sec-selftest` · `--json`。

## ビルドとテスト

```bash
cargo test --release
cargo build --release
./target/release/cartea-find --sec-selftest
```

## ライセンス

MIT ([LICENSE](LICENSE))。Cartea の構造は [Graphify](https://github.com/safishamsi/graphify)（MIT ライセンス）から着想を得ています。Cartea は Rust による独立した実装であり、Graphify のコードは含まれていません。
