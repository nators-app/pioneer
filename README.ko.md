# Pioneer: 순정 Rust 9단계 보안 개발 & 게임 아키텍처 컨텍스트 지도 스위트

**언어 선택**: [English](README.md) | **한국어** | [日本語](README.ja.md)

[![License: MIT](https://img.shields.io/badge/License-MIT-1E7A56.svg)](LICENSE)
[![Language: Pure Rust](https://img.shields.io/badge/Engine-Pure_Rust_Stdlib-1F1B16.svg)](scanner/Cargo.toml)
[![Context Map: Graphify v0.0.4](https://img.shields.io/badge/Context_Map-gamebook--graphify_v0.0.4-0D9488.svg)](gamebook-graphify/engine_rust/Cargo.toml)

**Pioneer**는 **Antigravity(제미나이)**, **Claude Code(클로드)**, **OpenAI Codex/GPT**에서 공통으로 동작하는 **100% 자체 제작 MIT 라이선스** 전역 스킬셋이자 외부 크레이트 의존성 제로(`stdlib` 전용) **순정 Rust** 엔지니어링 도구 모음입니다.

본 저장소는 저작권 및 라이선스 순수성을 위해 **외부 서드파티 파일을 저장소에 섞지 않고 100% 자체 제작 MIT 코드와 스킬만 수록**하며, 새 컴퓨터에서 작업할 때는 동봉된 설치 가이드([`AI_SETUP_GUIDE.md`](AI_SETUP_GUIDE.md))와 스크립트가 외부 필수 스킬 4종까지 **중복 여부를 먼저 검사해 이미 설치된 항목은 건너뛰고 없는 것만 공식 원본 GitHub에서 자동 설치**합니다.

---

## 1. 전체 스킬 트리 및 라이선스 구분표

```text
[최상위 실행 제어]
 ├─ /grill-me   (착수 전 허점 타격 · 대안 및 추천 이유 명시 인터뷰)
 └─ /goal       (컴파일 · 보안 감사 · 브라우저 검증 통과까지 자율 완주)
      │
      ├──► [축 A: 영상 교재화 · 정량 DB 축적] /youtube-book                 [자체 제작 · MIT]
      │      ├─ 상위 포맷 · 문장 헌법 상속
      │      │   ├─ /youtube-ui-pro                                         [자체 제작 · MIT]
      │      │   ├─ /unslop          (외부 참조: github.com/heydamir/unslop) [원본 · CC-BY-4.0]
      │      │   └─ /humanizer       (외부 참조: github.com/blader/humanizer)[원본 · MIT]
      │      ├─ 상위 문서 경계 헌법 상속
      │      │   └─ /youtube-prd (+ intake / cast-world / story-cut / audit)[자체 제작 · MIT]
      │      ├─ 역공학 분석 엔진군
      │      │   ├─ /reverse-engineer-anything (github.com/morluto/rea)     [원본 · MIT]
      │      │   ├─ /rea-video       (github.com/JuneYaooo/rea-video)       [원본 · Apache-2.0]
      │      │   └─ /website-rea-reverse-engineer                           [자체 제작 · MIT]
      │      └─ 정량 스키마 누적 ──► gamebook-graphify (순정 Rust v0.0.4)   [자체 제작 · MIT]
      │
      └──► [축 B: 순정 Rust 9단계 보안 개발] /program-maker                 [자체 제작 · MIT]
             ├─ 컨텍스트 격리 원칙: 실전 게임 제작 시 Graphify 지도만 읽고 인간용 교재는 열람 금지
             ├─ 1단계: /program-1st-personal   (비밀키 · .env · .gitignore · 정적 호스팅 일괄탈취 봉쇄)
             ├─ 2단계: /program-2nd-database   (순정 Rust DB 스키마 잠금 · 최소권한 분리)
             ├─ 3단계: /program-3rd-backend    (순정 Rust 백엔드 재구축 · 인젝션/IDOR 차단)
             ├─ 4단계: /program-4th-frontend   (프론트<->백엔드 통신 결속 · 중간 경로 유출 차단)
             ├─ 5단계: /program-5th-uiux       (탈슬롭 UI 디자인 · XSS/CSRF/업로드 보안)
             ├─ 6단계: /program-6th-mcp        (AI 3대장 CLI · stdio MCP 경로 샌드박스)
             ├─ 7단계: /program-7th-security   (127.0.0.1 격리 해커 레드팀 침투 테스트)
             ├─ 8단계: /program-8th-github     (작가 승인 게이트 · 전체 Git 커밋 이력 비밀 스캔)
             ├─ 9단계: /program-9th-update     (사후 기능 추가 시 재진입 단계 라우팅 가이드)
             └─ 내장 순정 Rust 보안 스캐너: pioneer-sec-audit               [자체 제작 · MIT]
```

---

## 2. 2세션 컨텍스트 격리 아키텍처 (인간용 전자책 vs 에이전트용 컨텍스트 지도)

1. **학습 · 데이터 축적 세션 (`/youtube-book`)**:
   - 유튜브 강의를 분석해 사람이 읽고 공부하는 인터랙티브 전자책(HTML/MD)을 만들고, 그 안의 정량 규칙과 테이블 연결 정보만 뽑아 독립 프로그램인 **`gamebook-graphify`**에 계속 축적합니다.
2. **실전 게임 · 프로그램 제작 세션 (`/program-maker` + `gamebook-graphify`)**:
   - 에이전트는 무거운 인간용 전자책 원고를 읽지 않고 오직 **`gamebook-graphify` 컨텍스트 지도(`graph.latest.json`)만 단독 참조**해 컨텍스트 오염을 원천 차단합니다.
   - 컨텍스트 지도에서 해당 게임에 필요한 데이터만 추출해 `1~14번` 고정 대분류 기획서(`PRD·GDD·ASSET·DB`)와 기초 선행 `OX` 체크리스트를 먼저 세운 뒤(1·2계층 DB 미확정 시 4계층 그래픽 선행 경보), 9단계 보안 게이트로 게임을 완성합니다.

---

## 3. 수록된 순정 Rust 독립 엔진 3종

1. **`pioneer-sec-audit`** (`scanner/`): 하드코딩 API 키, OS 사용자 계정 경로, `.gitignore` 누락, 전체 Git 커밋 이력(`--git-history`)을 검사하는 무의존성 순정 Rust 보안 감사기 및 `stdio` MCP 서버.
2. **`gamebook-graphify` (`v0.0.4`)** (`gamebook-graphify/`):
   - **폴더명 무관 100% 상대경로 인식**: 폴더 이름을 `..\catagorism` 등 무엇으로 바꾸거나 자료 소스 폴더(`--source`)를 다른 위치에 따로 두어도 `graphify.anchor.json` 상대경로와 폴더 내장 `./_builtin_sources/`로 끊김 없이 작동합니다.
   - **원클릭 GUI 구축 스튜디오 (`0% -> 100% -> 구축 완료`)**: `00_지도구축_스튜디오_실행.cmd` 더블클릭(또는 `gamebook-graphify gui`) 시 전용 앱 창이 열리며, 외부 업로드 파일을 자동 수집해 실시간 진행률(`%`)과 `구축 완료 · 100%` 상태를 표시하고 지도를 즉시 갱신합니다.
3. **`episode-lab-rust` (`v0.0.2`)** (`templates/gamebook_v0_0_02/`): 6대 게임 기획 에이전트 SPEC(`0번 PD · 리드 DAG · 시스템 TBD 변수 스텁 · 컨텐츠 예산 · 레벨링 곡선 · 밸런스 시드 고정 1,000회 전투 시뮬레이터`) 기계 검증 크레이트.

---

## 4. 새 컴퓨터에서 AI에게 시켜 한 번에 설치하기 (중복 자동 건너뜀)

새 PC에서 Claude Code, Antigravity, Codex 등 어떤 AI 에이전트에게든 아래 한 줄만 입력하면 됩니다.
> `"https://github.com/nators-app/pioneer 저장소를 클론하고 AI_SETUP_GUIDE.md 절차에 따라 자체 MIT 스킬·순정 Rust 엔진과 외부 참조 스킬 4종을 전역 설치해줘(이미 설치된 스킬은 중복 설치하지 말고 건너뛸 것)."`

직접 터미널에서 실행할 경우:
```powershell
# Windows PowerShell (외부 스킬 4종 무중복 일괄 설치 포함)
git clone https://github.com/nators-app/pioneer.git
cd pioneer
powershell -ExecutionPolicy Bypass -File .\install.ps1 -WithExternal
```
```bash
# macOS / Linux (외부 스킬 4종 무중복 일괄 설치 포함)
git clone https://github.com/nators-app/pioneer.git
cd pioneer
chmod +x install.sh && ./install.sh --with-external
```

---

## 5. 라이선스 및 외부 참조 스킬 출처 명기

- **본 저장소 수록 전체 코드 및 스킬 18종 (`pioneer-sec-audit`, `gamebook-graphify` 포함)**: **[MIT License](LICENSE)** (`Copyright (c) 2026 nators-app`)
- **외부 참조 스킬 4종 (본 저장소에는 소스 미포함 · `-WithExternal` 실행 시 공식 저장소에서 미설치 항목만 자동 수신)**:
  - `/reverse-engineer-anything`: https://github.com/morluto/rea (`MIT`)
  - `/humanizer`: https://github.com/blader/humanizer (`MIT`, Siqi Chen)
  - `/rea-video`: https://github.com/JuneYaooo/rea-video (`Apache-2.0`, JuneYaooo)
  - `/unslop`: https://github.com/heydamir/unslop (`CC-BY-4.0`, Damir Sokolovsky `@heydamir`)
