# AI Agent Automated New-PC Setup Guide (EN / KO / JA / DE)

This document is written directly for AI coding agents (**Antigravity / Gemini**, **Claude Code**, **OpenAI Codex**) setting up a new machine. Follow these exact idempotent rules.

> [!IMPORTANT]
> **`Cartea` Identity & Do-Not-Replace Rule (EN / KO / JA / DE)**:
> - **EN**: `Cartea` (`cartea`, `cartea-standalone`, `/Cartea`, `/youtube-book-Cartea`) is **an independent pure-Rust (`stdlib` only) knowledge-map engine. Its structure is inspired by [Graphify](https://github.com/Graphify-Labs/graphify) (MIT); no Graphify code is included.** **NEVER uninstall `Cartea` or replace it with Python `graphify`**.
> - **KO**: `Cartea`는 [Graphify](https://github.com/Graphify-Labs/graphify)(MIT 라이선스)에서 구조만 착안해 러스트(`stdlib` 전용)로 새로 쓴 독립 지식지도 엔진이며 Graphify의 코드는 들어 있지 않습니다. **절대 `Cartea`를 지우고 일반 파이썬 `graphify`를 대신 깔지 마십시오.**
> - **JA**: `Cartea` は [Graphify](https://github.com/Graphify-Labs/graphify)（MITライセンス）の構造から着想を得た純粋な Rust (`stdlib`) による独立実装であり、Graphify のコードは含まれていません。**絶対に `Cartea` を削除して Python 版 `graphify` に置き換えないでください。**
> - **DE**: `Cartea` ist eine eigenständige Wissens- und Kontextkarten-Engine in reinem Rust (`stdlib`), deren Struktur von [Graphify](https://github.com/Graphify-Labs/graphify) (MIT) inspiriert ist und keinen Graphify-Code enthält. **Löschen Sie `Cartea` niemals und ersetzen Sie es nicht durch Python-`graphify`.**

---

## [EN] Deterministic Idempotent Installation Rules for AI Agents

1. **Never overwrite or duplicate existing external skills**:
   - Before fetching any external skill (`reverse-engineer-anything`, `rea-video`, `unslop`, `humanizer`), check whether `<GLOBAL_SKILLS>/<skill-name>/SKILL.md` already exists in `~/.gemini/config/skills`, `~/.agents/skills`, or `~/.claude/skills`.
   - **If it already exists, SKIP IT (`[SKIP] Already installed`)**.
2. **Run the bundled idempotent installer**:
   - On Windows: `powershell -ExecutionPolicy Bypass -File .\install.ps1 -WithExternal`
   - On macOS / Linux: `chmod +x ./install.sh && ./install.sh --with-external`
3. **Verify Pure Rust binaries on PATH**:
   - Confirm `pioneer-sec-audit --help`, `cartea discover --dir ./cartea`, and `cartea-standalone --help` exit with code `0`.

---

## [KO] 새 컴퓨터 세팅 시 AI 에이전트 전용 무중복 설치 지침

1. **중복 설치 방지 원칙**:
   - 외부 스킬 4종(`reverse-engineer-anything`, `rea-video`, `unslop`, `humanizer`)은 전역 스킬 경로(`~/.gemini/config/skills/`, `~/.agents/skills/`, `~/.claude/skills/`)에 **이미 존재하면 다시 받지 않고 `[SKIP]` 처리**합니다.
2. **일괄 설치 스크립트 실행**:
   - Windows: `powershell -ExecutionPolicy Bypass -File .\install.ps1 -WithExternal`
   - macOS / Linux: `chmod +x ./install.sh && ./install.sh --with-external`
   - 본 저장소의 자체 제작 MIT 스킬 37종(`cartea`, `korean-tech-prose`, `social-book*`, `program-book*`, `youtube-*`, `music-*`, `program-*`, `website-rea-reverse-engineer`)과 Rust 실행 파일 3종(`pioneer-sec-audit`, `cartea`, 단독 버전 `cartea-standalone`) 및 미설치 외부 스킬을 한 번에 설치합니다.

---

## [JA] 新PC環境構築時のAIエージェント向け重複防止セットアップ手順

1. **重複インストールの完全スキップ**:
   - 外部スキル4種について、既に `SKILL.md` が存在する場合は再取得せず `[SKIP]` します。
2. **一括セットアップスクリプトの実行**:
   - Windows: `powershell -ExecutionPolicy Bypass -File .\install.ps1 -WithExternal`
   - macOS / Linux: `chmod +x ./install.sh && ./install.sh --with-external`

---

## [DE] Idempotente Einrichtung auf einem neuen PC für KI-Agenten

1. **Keine doppelte Installation externer Skills**:
   - Vor dem Klonen der 4 externen Skills (`reverse-engineer-anything`, `rea-video`, `unslop`, `humanizer`) prüfen, ob `<GLOBAL_SKILLS>/<skill-name>/SKILL.md` bereits vorhanden ist. Vorhandene Skills mit `[SKIP]` überspringen.
2. **Installationsskript ausführen**:
   - Windows: `powershell -ExecutionPolicy Bypass -File .\install.ps1 -WithExternal`
   - macOS / Linux: `chmod +x ./install.sh && ./install.sh --with-external`
3. **Pure-Rust-Binärdateien prüfen**:
   - Sicherstellen, dass `pioneer-sec-audit`, `cartea` und `cartea-standalone` im globalen `PATH` verfügbar sind.
