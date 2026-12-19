# Pioneer: 순정 Rust 9단계 보안 개발 & Cartea 다층 물리 격리 컨텍스트 지도 스위트

**언어 선택**: [English](README.md) | **한국어** | [日本語](README.ja.md)

[![License: MIT](https://img.shields.io/badge/License-MIT-1E7A56.svg)](LICENSE)
[![Language: Pure Rust](https://img.shields.io/badge/Engine-Pure_Rust_Stdlib-1F1B16.svg)](scanner/Cargo.toml)
[![Context Map: Cartea v0.1.0](https://img.shields.io/badge/Context_Map-Cartea_v0.1.0_(Rust_Fork_of_Graphify)-0D9488.svg)](cartea/engine_rust/Cargo.toml)

**Pioneer**는 **Antigravity(제미나이)**, **Claude Code(클로드)**, **OpenAI Codex/GPT**에서 공통으로 동작하는 **100% 자체 제작 MIT 라이선스** 전역 스킬셋(22종)이자 외부 크레이트 의존성 제로(`stdlib` 전용) **순정 Rust** 엔지니어링 도구 모음입니다.

> [!IMPORTANT]
> **`Cartea` 정체성 안내 (절대 일반 파이썬 `graphify`로 덮어쓰거나 지우지 마십시오)**
> `Cartea`(`cartea/`, `/Cartea`, `/youtube-book-Cartea`)는 MIT 라이선스 `Graphify` 지식그래프 개념을 우리 생태계(`5계층 기초 잠금` · `N개 물리 격리 카트리지 지도` · `무단 묵살 금지 No Silent Veto` · `영문 _Cartea_run.bat GUI 스튜디오`)에 맞춰 **처음부터 순정 Rust(`stdlib`)로 새로 구축한 포크(Rebuilt Fork) 엔진**입니다.
> 기존 파이썬 `graphify`와의 설치 충돌을 막기 위해 `Cartea`라는 고유 이름을 사용합니다. **`Cartea`를 삭제하고 일반 파이썬 `graphify`를 대신 설치하면 `/program-maker`와 `/youtube-book`의 지도 연동이 작동하지 않으니 주의해 주십시오.**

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
      │      ├─ /Cartea                       (순정 Rust 다층 물리 격리 컨텍스트 지도 코어)       [자체 제작 · MIT]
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

## 2. 다층 N개 물리 격리 지도 & 무단 묵살 금지(`No Silent Veto`) 아키텍처

1. **과목별 참고서 책꽂이 구조 (`cartea.atlas.json` + N개 독립 지도 폴더)**:
   - `1번 게임 구축 본지도(blueprint)`, `2번 재미 판별 심사 실험 지도(judge_lab)`, `3번 유튜버 추천·홍보 맥락 지도(yt_pitch_context)`, `4번 강의 알고리즘 지도(yt_algo_discovery)`, `5번 GEO 글로벌 홍보 지도(geo_marketing)` 등 주제마다 폴더와 `cartea.anchor.json`을 물리적으로 완전히 격리해 데이터 오염을 차단합니다.
2. **신호등 3등급(`LOCKED_SPEC` · `OBSERVATION` · `EXPERIMENTAL`) & 무단 묵살 금지**:
   - 강의 관찰 메모나 실험 중인 심사 기준표가 기존 기획과 부딪힐 때 에이전트가 혼자 *"삐빗 부적합"*이라며 몰래 빼버리는 행위를 금지하고, 반드시 `/grill-me`로 중학생도 이해하기 쉬운 찬반 이유를 들어 작가님께 먼저 여쭙습니다.
3. **전 세계 OS 호환 영문 실행기 (`_Cartea_run.bat` / `_Cartea_run.sh`)**:
   - 어떤 언어의 Windows/macOS/Linux에서도 코드페이지 깨짐 없이 더블클릭 한 번으로 `0% -> 100% -> 구축 완료` 실시간 GUI 스튜디오가 실행됩니다.

---

## 3. 새 컴퓨터에서 AI에게 시켜 한 번에 설치하기 (중복 자동 건너뜀)

> `"https://github.com/nators-app/pioneer 저장소를 클론하고 AI_SETUP_GUIDE.md 절차에 따라 자체 MIT 스킬 22종·순정 Rust 엔진(pioneer-sec-audit, cartea)과 외부 참조 스킬 4종을 전역 설치해줘(이미 설치된 스킬은 건너뛸 것)."`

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

- **본 저장소 수록 전체 코드·순정 Rust 엔진 3종(`pioneer-sec-audit`, `cartea`, `episode-lab-rust`) 및 자체 스킬 22종**: **[MIT License](LICENSE)** (`Copyright (c) 2026 nators-app`)
- **외부 참조 스킬 4종 (저장소 내 소스 미포함 · `-WithExternal` 실행 시 공식 원본에서 미설치 항목만 자동 수신)**:
  - `/reverse-engineer-anything`: https://github.com/morluto/rea (`MIT`)
  - `/humanizer`: https://github.com/blader/humanizer (`MIT`, Siqi Chen)
  - `/rea-video`: https://github.com/JuneYaooo/rea-video (`Apache-2.0`, JuneYaooo)
  - `/unslop`: https://github.com/heydamir/unslop (`CC-BY-4.0`, Damir Sokolovsky `@heydamir`)
