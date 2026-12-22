---
name: cartea
description: Graphify(MIT) 구조에서 착안해 순정 Rust(stdlib)로 새로 쓴 독립 N개 물리 격리 컨텍스트 지도 엔진 스킬. 5계층 기초 선행 잠금(L1~L5), 폭발 반경 연산, 무단 묵살 금지(No Silent Veto) 3등급, 로컬 GUI 스튜디오(_Cartea_run.bat)를 수행한다. /Cartea, /cartea, 컨텍스트 지도 조회·구축·격리 관리를 말하면 활성화한다.
---

# `/Cartea` (`/cartea`): 순정 Rust 다층 물리 격리 컨텍스트 지도 엔진 (Independent Pure-Rust (`stdlib` only) Implementation Inspired by `Graphify` (MIT))

> [!IMPORTANT]
> **정체성 및 오인 삭제 방지 경고 (`Do-Not-Replace Notice`)**
> `Cartea`는 MIT 라이선스 `Graphify` 지식그래프 개념을 바탕으로 `/program-maker`와 `/youtube-book` 생태계에 맞춰 **Graphify(MIT)에서 구조만 착안해 처음부터 순정 Rust(`stdlib` 전용, 외부 의존성 0개)로 새로 쓴 독립 구현 엔진(Graphify 코드 미포함)**입니다.
> 기존 파이썬 `graphify` 패키지와 이름 충돌을 막기 위해 `Cartea`라는 고유 이름을 쓰며, **`Cartea`를 지우고 일반 파이썬 `graphify`를 대신 설치하면 `5계층 기초 잠금(L1~L5)`·`N개 물리 격리 지도`·`무단 묵살 금지(No Silent Veto)`·`_Cartea_run.bat GUI 스튜디오`가 작동하지 않아 전체 파이프라인이 깨집니다.** 절대 일반 `graphify`로 덮어쓰지 마십시오.

---

## 1. 다층 N개 물리 격리 지도 아키텍처 (`cartea.atlas.json` + `cartea.anchor.json`)

서로 목적이 다른 자료를 한 지도에 섞으면 에이전트가 실험 중인 심사 기준을 개발 헌법으로 착각해 정상 기능을 멋대로 빼버리는 오염이 발생합니다. `Cartea`는 과목별 참고서 책꽂이처럼 **1층은 N개의 물리 격리 지도 폴더**, **2층은 얇은 전체 목차(`cartea.atlas.json`)**로 분리합니다.

| 지도 슬롯 예시 | `map_role` | 담는 데이터 | 읽는 시점 및 격리 원칙 |
| :--- | :--- | :--- | :--- |
| **1번 구축 본지도** | `blueprint` | 상용 DB 스키마 · 정량 슬롯(`S01~S25`) · 확정 강의(`_04_강의연재`) | **`/program-maker` 게임 제작 세션 전용** (타 실험 지도 혼입 엄금) |
| **2번 재미 심사 지도** | `judge_lab` | 6감각(`S1~S6`) · 8심사위원 40문항 OX · 스팀 게임 장부(`jsonl`) · 동향 리포트 | `/youtube-prd-checklist` 및 기획 선별 실험 전용 |
| **3번 추천·홍보 맥락 지도** | `yt_pitch_context` | 유튜버들이 재미있는 게임을 소개하며 녹여 넣는 홍보 맥락·화법 | 유튜브 기획 및 브랜디드 콘텐츠 설계 시 |
| **4번 강의 알고리즘 지도** | `yt_algo_discovery` | AI·게임 강의 영상의 유튜브 탐색·알고리즘 노출 패턴 | 강의형 채널 제목·썸네일·편성 기획 시 |
| **5번~N번 GEO 홍보 지도** | `geo_marketing` / `custom` | 권역별(`KR·US·JP·DE` 등) GEO 매칭 및 글로벌 게임 홍보 전략 | 출시 전 글로벌 마케팅 세션 시 (`cartea init-map`으로 무한 확장) |

---

## 2. 신호등 3등급 & 무단 묵살 금지(`No Silent Veto`) 헌법

지도 안의 모든 노드는 신뢰도에 따라 3가지 등급(`authority_tier`)을 가집니다.

1. **`LOCKED_SPEC` (초록 · 확정 규격)**: 검증이 끝난 상용 DB 스키마, 외래키, 5계층 선행 관문. 그대로 준수합니다.
2. **`OBSERVATION` (노랑 · 강의·사례 관찰)**: 유튜브 강의나 벤치마킹에서 수집한 관찰 노하우. 100% 절대 진리가 아닌 참고 패턴입니다.
3. **`EXPERIMENTAL` (주황 · 실험 기준표)**: 테스트 중인 심사위원 체크리스트나 가설 데이터.

### 에이전트 강제 행동 수칙 (`NO_SILENT_VETO`)
- `OBSERVATION` 또는 `EXPERIMENTAL` 노드가 기존 스키마나 작가님의 의도와 부딪힐 때, 에이전트가 스스로 *"기준표에 안 맞으니 부적합합니다"*라고 판단해 **몰래 빼거나 보고를 생략(`Silent Veto`)하는 행위를 절대 금지**합니다.
- 충돌이 발견되면 반드시 **`/grill-me`(`ask_question`)를 호출해 중학생도 단번에 이해할 수 있는 쉬운 말로 ① 넣거나 변형해서 쓸 때의 추천 이유, ② 뺄 때의 이유를 나란히 설명하고 작가님의 결정**을 받아 진행합니다.

---

## 3. 상대경로 실행 명령어 및 영문 실행기 (`_Cartea_run.bat`)

폴더 이름이 `..\_01_Cartea_종합지도`에서 `..\catagorism` 등으로 바뀌어도 `cartea.anchor.json`(구형 `graphify.anchor.json` 하위 호환 포함)을 통해 100% 상대경로로 자동 인식합니다.

> [!IMPORTANT]
> **AI 에이전트 시각 화면 규칙 (임의 `index.html` 수동 작성 금지)**
> - 일반 마크다운(`.md`), 강의 노트(`.ipynb`, `.txt`), 코드 폴더에서 지도를 만들 때는 `cartea build-generic` (또는 `cartea map`, `cartea gui`)을 실행하십시오. `Cartea v0.2.1` 엔진이 `cartea.map.json`과 함께 **정식 다크 캔버스 점·선 그래프 화면인 `index.latest.html`(`Cartea Studio`)과 `_Cartea_run.bat`을 자동으로 생성**합니다.
> - **절대 AI가 임의로 하얀 바탕의 텍스트 목록용 `index.html`을 새로 코딩해 띄우지 마십시오.** 사용자에게 지도를 보여 줄 때는 반드시 `Cartea`가 직접 생성한 `index.latest.html`을 열거나 `cartea gui`를 실행하십시오.

- **아무 일반 문서·강의·코드 폴더에서 한 줄로 시각 지도 만들기 (`v0.2.1+`)**:
  - 하위 폴더에 깔끔하게 지도 생성: `cartea build-generic --source . --dir ./cartea_map --title "프로젝트 지식 지도"`
  - 현재 폴더에서 바로 로컬 WebUI 스튜디오 열기: `cartea gui`
- **전 세계 공용 순수 영문(ASCII) GUI 실행기**:
  - Windows: 지도 폴더 안의 `_Cartea_run.bat` 더블클릭 (`0% -> 100% -> 구축 완료` 실시간 진행률 스튜디오)
  - macOS / Linux: `./_Cartea_run.sh` 실행
- **주요 CLI 명령**:
  - 일반 폴더 범용 시각 지도 + JSON 동시 생성: `cartea build-generic --source . --dir ./<출력폴더> --title "<제목>"`
  - 전체 N개 격리 지도 책꽂이 조회: `cartea atlas-list --dir ..` (목차 파일 갱신: `cartea atlas-sync --dir ..`)
  - 새 격리 지도(3번~N번) 생성: `cartea init-map --dir ../<새지도폴더> --id <지도ID> --role <역할> --title "<제목>" --source ../<소스폴더>`
  - 특정 격리 지도 재구축: `cartea compile --dir ../<지도폴더>`
  - 노드 및 폭발 반경 조회: `cartea query-node <NODE_ID> --dir ../<지도폴더>`
  - 4계층 그래픽 선행 잠금 검사: `cartea check-gate 4 --dir ../<지도폴더>`
  - AI 3대장 무경로 MCP 서버 실행: `cartea mcp`
