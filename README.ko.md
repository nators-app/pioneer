# Pioneer: 순정 Rust 9단계 보안 개발 & Cartea 다층 물리 격리 컨텍스트 지도 스위트

**언어 선택**: [English](README.md) | **한국어** | [日本語](README.ja.md) | [Deutsch](README.de.md)

[![License: MIT](https://img.shields.io/badge/License-MIT-1E7A56.svg)](LICENSE)
[![Language: Pure Rust](https://img.shields.io/badge/Engine-Pure_Rust_Stdlib-1F1B16.svg)](scanner/Cargo.toml)
[![Context Map: Cartea v0.2.0](https://img.shields.io/badge/Context_Map-Cartea_v0.2.0_(Independent_Pure_Rust)-0D9488.svg)](cartea/engine_rust/Cargo.toml)

**Pioneer**는 **Antigravity(제미나이)**, **Claude Code(클로드)**, **OpenAI Codex/GPT**에서 공통으로 동작하는 **100% 자체 제작 MIT 라이선스** 전역 스킬셋(22종)이자 외부 크레이트 의존성 제로(`stdlib` 전용) **순정 Rust** 엔지니어링 도구 모음입니다.

> [!IMPORTANT]
> **`Cartea` 정체성 안내 (절대 일반 파이썬 `graphify`로 덮어쓰거나 지우지 마십시오)**
> `Cartea`(`cartea/`, `/Cartea`, `/youtube-book-Cartea`)는 **[Graphify](https://github.com/Graphify-Labs/graphify)(MIT 라이선스)의 구조에서 착안해 처음부터 순정 Rust(`stdlib` 전용)로 새로 쓴 독립 지식지도 엔진이며, Graphify의 코드는 들어 있지 않습니다.**
> 파이썬 `graphify`와의 설치 충돌을 막기 위해 `Cartea`라는 고유 이름을 사용합니다. **`Cartea`를 삭제하고 일반 파이썬 `graphify`를 대신 설치하면 `/program-maker`와 `/youtube-book`의 지도 연동이 작동하지 않으니 주의해 주십시오.**

---

## 1. 전체 스킬 트리 및 모체 자동 분기 구조 (자체 MIT 22종 + 외부 참조 4종)

```text
[최상위 실행 제어]
 ├─ /grill-me   (착수 전 허점 진단 · 중학생도 이해하기 쉬운 찬반 추천 이유 인터뷰)
 └─ /goal       (컴파일 · 보안 감사 · 브라우저 검증 통과까지 자율 완주)
      │
      ├──► [축 A: 영상 교재화 · 미반영 일괄 수집 · N개 격리 지도]
      │      ├─ /youtube-book                 (1영상 -> 듀얼 스위치 HTML 본교재 + 4문서 구축)     [자체 제작 · MIT]
      │      ├─ /youtube-book-Cartea          (미반영 분석자료 일괄 수집 -> N개 격리 지도 배치)   [자체 제작 · MIT]
      │      ├─ /Cartea                       (순정 Rust 독립 구현 다층 물리 격리 컨텍스트 지도)  [자체 제작 · MIT]
      │      ├─ 시각 · 문장 탈슬롭 헌법
      │      │   ├─ /youtube-ui-pro                                                               [자체 제작 · MIT]
      │      │   ├─ /unslop                   (외부 참조: github.com/heydamir/unslop)             [원본 · CC-BY-4.0]
      │      │   └─ /humanizer                (외부 참조: github.com/blader/humanizer)            [원본 · MIT]
      │      ├─ 유튜브 모체 1-Command 자동 분기 라우터
      │      │   └─ /youtube-prd              (자연어 발화를 읽고 1·2·3 자동 실행 또는 번호 질문) [자체 제작 · MIT]
      │      │       ├─ [1] 단일 16:9 롱폼 제작 (+ intake / cast-world / story-cut / global-audit)[자체 제작 · MIT]
      │      │       ├─ [2] /youtube-prd-channel   (4개국 급성장 채널 포렌식 & 100문항 OX 마스터) [자체 제작 · MIT]
      │      │       └─ [3] /youtube-prd-checklist (6감각 발굴 & 범용 8심사위원 40문항 OX 재미심사)[자체 제작 · MIT]
      │      └─ 역공학 분석 엔진군
      │          ├─ /reverse-engineer-anything (github.com/morluto/rea)                           [원본 · MIT]
      │          ├─ /rea-video                 (github.com/JuneYaooo/rea-video)                   [원본 · Apache-2.0]
      │          └─ /website-rea-reverse-engineer                                                 [자체 제작 · MIT]
      │
      └──► [축 B: 순정 Rust 9단계 보안 개발] /program-maker                                       [자체 제작 · MIT]
             ├─ 컨텍스트 격리 원칙: 실전 게임 개발 시 Cartea `role=blueprint` 본지도만 읽고 인간용 교재·심사 실험 지도는 열람 금지
             ├─ 1단계~9단계: /program-1st-personal ~ /program-9th-update                          [자체 제작 · MIT]
             └─ 내장 순정 Rust 보안 스캐너: pioneer-sec-audit                                     [자체 제작 · MIT]
```

---

## 2. 수록된 순정 Rust 엔진 구성 (`stdlib` 전용 · 외부 부품 0개)

1. **`cartea` (`v0.2.0`, `cartea/engine_rust/`)**:
   - **단일 허용 뿌리 구속 및 루프백 철통 보안**: `..` 상위 이탈 원천 차단(`canonicalize` + `starts_with(allowed_root)`), DNS 리바인딩 방어(`Host` · `Origin` 포트 일치 강제), 운영체제 난수(`RandomState` + `SHA-256`) 토큰, 연결별 읽기 타임아웃(`3초`) 및 스레드 분리, HTTP 주소 `?dir=`/`?source=` 입력 차단.
   - **낱장별 `SHA-256` 지문 및 N개 물리 격리**: `graph.latest.json`과 `cartea.atlas.json`의 모든 낱장·마디마다 표준 `SHA-256` 지문을 기록해 변경 여부를 즉시 판별합니다.
2. **`cartea-standalone` (`v0.2.0`, `cartea/standalone_cli/`)**:
   - **무네트워크 · 무GUI 단독 명령형 실행판**: `std::net`·HTTP·브라우저 실행 코드가 한 줄도 없는 단일 윈도우 실행 파일입니다. 넘겨받은 뿌리 폴더 하나(예: `_Archive`) 안만 읽어 범용 지도 JSON(`낱장 번호 sheet_no` · `sha256 지문` · 범용 마디 `sheet/section/term` · 핵심 낱말 별칭 `aliases` · 이음 `edges`)을 만들고 바로 끝납니다.
3. **`pioneer-sec-audit` (`scanner/`) & `episode-lab-rust` (`templates/gamebook_v0_0_02/`)**:
   - 순정 Rust 비밀키·계정경로 Git 이력 감사기 및 6대 기획 에이전트 SPEC 기계 검증기.

---

## 3. 새 컴퓨터에서 AI에게 시켜 한 번에 설치하기 (중복 자동 건너뜀)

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

## 4. 라이선스 및 외부 참조 스킬 출처

- **본 저장소 수록 전체 코드·순정 Rust 엔진 4종(`pioneer-sec-audit`, `cartea`, `cartea-standalone`, `episode-lab-rust`) 및 자체 스킬 22종**: **[MIT License](LICENSE)** (`Copyright (c) 2026 nators-app`)
- **외부 참조 스킬 4종 (저장소 내 소스 미포함 · `-WithExternal` 실행 시 공식 원본에서 미설치 항목만 자동 수신)**:
  - `/reverse-engineer-anything`: https://github.com/morluto/rea (`MIT`)
  - `/humanizer`: https://github.com/blader/humanizer (`MIT`, Siqi Chen)
  - `/rea-video`: https://github.com/JuneYaooo/rea-video (`Apache-2.0`, JuneYaooo)
  - `/unslop`: https://github.com/heydamir/unslop (`CC-BY-4.0`, Damir Sokolovsky `@heydamir`)

**감사의 말** — Cartea의 구조는 [Graphify](https://github.com/Graphify-Labs/graphify)(MIT 라이선스)에서 착안했습니다. Cartea는 러스트로 새로 쓴 독립 구현이며, Graphify의 코드는 들어 있지 않습니다.
