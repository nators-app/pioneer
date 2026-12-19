# AI Agent Automated New-PC Setup Guide (EN / KO / JA)

This document is written directly for AI coding agents (**Antigravity / Gemini**, **Claude Code**, **OpenAI Codex**) setting up a new machine. Follow these exact idempotent rules.

> [!IMPORTANT]
> **`Cartea` Identity & Do-Not-Replace Rule (EN / KO / JA)**:
> - **EN**: `Cartea` (`cartea`, `/Cartea`, `/youtube-book-Cartea`) is Pioneer's **Pure Rust (`stdlib`, zero-dependency) rebuilt fork of MIT `Graphify`**, extended with 5-Layer Foundation Locks, N-Map Physical Isolation (`cartea.atlas.json`), and `No Silent Veto` authority tiers. **NEVER uninstall `Cartea` or replace it with upstream Python `graphify`**.
> - **KO**: `Cartea`는 MIT `Graphify`를 순정 Rust(`stdlib`)로 새로 구축한 포크 엔진입니다. **절대 `Cartea`를 지우고 일반 파이썬 `graphify`를 대신 깔지 마십시오**(`/program-maker` 및 `/youtube-book` 연동이 깨집니다).
> - **JA**: `Cartea` は MIT `Graphify` を純粋な Rust (`stdlib`) で再構築したフォークエンジンです。**絶対に `Cartea` を削除して Python 版 `graphify` に置き換えないでください。**

---

## [EN] Deterministic Idempotent Installation Rules for AI Agents

1. **Never overwrite or duplicate existing external skills**:
   - Before fetching any external skill (`reverse-engineer-anything`, `rea-video`, `unslop`, `humanizer`), check whether `<GLOBAL_SKILLS>/<skill-name>/SKILL.md` already exists in `~/.gemini/config/skills`, `~/.agents/skills`, or `~/.claude/skills`.
   - **If it already exists, SKIP IT (`[SKIP] Already installed`)**.
2. **Run the bundled idempotent installer**:
   - On Windows: `powershell -ExecutionPolicy Bypass -File .\install.ps1 -WithExternal`
   - On macOS / Linux: `chmod +x ./install.sh && ./install.sh --with-external`
3. **Verify Pure Rust binaries on PATH**:
   - Confirm `pioneer-sec-audit --help` and `cartea discover --dir ./cartea` exit with code `0`.

---

## [KO] 새 컴퓨터 세팅 시 AI 에이전트 전용 무중복 설치 지침

작가님이 새 컴퓨터에서 `"이 저장소 설치 가이드대로 세팅해줘"`라고 지시하면 에이전트는 아래 순서를 그대로 실행합니다.

1. **중복 설치 방지 원칙**:
   - 외부 스킬 4종(`reverse-engineer-anything`, `rea-video`, `unslop`, `humanizer`)은 각 스킬 폴더(`SKILL.md`)가 전역 스킬 경로(`~/.gemini/config/skills/`, `~/.agents/skills/`, `~/.claude/skills/`)에 **이미 존재하면 절대 다시 받지 않고 `[SKIP]` 처리**합니다.
2. **일괄 설치 스크립트 실행**:
   - Windows: `powershell -ExecutionPolicy Bypass -File .\install.ps1 -WithExternal`
   - macOS / Linux: `chmod +x ./install.sh && ./install.sh --with-external`
   - 이 스크립트는 ① 본 저장소의 자체 제작 MIT 스킬 22종(`/program-maker` 10종 + `/Cartea` · `/youtube-book-Cartea` + `/youtube-prd` 모체 라우터 및 `-channel` · `-checklist` 등 12종) 설치, ② `pioneer-sec-audit` 및 `cartea v0.1.0` 순정 Rust 전역 `cargo install`, ③ 미설치 외부 스킬 공식 GitHub 수신을 한 번에 수행합니다.
3. **외부 스킬 공식 원본 GitHub 경로**:
   - `reverse-engineer-anything` (`MIT`): `https://github.com/morluto/rea.git`
   - `humanizer` (`MIT`): `https://github.com/blader/humanizer.git`
   - `rea-video` (`Apache-2.0`): `https://github.com/JuneYaooo/rea-video.git`
   - `unslop` (`CC-BY-4.0`): `https://github.com/heydamir/unslop.git`

---

## [JA] 新PC環境構築時のAIエージェント向け重複防止セットアップ手順

1. **重複インストールの完全スキップ**:
   - 外部スキル4種 (`reverse-engineer-anything`, `rea-video`, `unslop`, `humanizer`) について、グローバルスキルディレクトリ内に既に `SKILL.md` が存在する場合は再取得せず `[SKIP]` します。
2. **一括セットアップスクリプトの実行**:
   - Windows: `powershell -ExecutionPolicy Bypass -File .\install.ps1 -WithExternal`
   - macOS / Linux: `chmod +x ./install.sh && ./install.sh --with-external`
3. **動作確認**:
   - `pioneer-sec-audit` と `cartea` が `cargo install` によりグローバル `PATH` に登録されたことを確認して完了報告を行います。
