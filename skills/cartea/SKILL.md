---
name: cartea
description: Graphify(MIT) 구조에서 착안해 순정 Rust(stdlib)로 새로 쓴 독립 N개 물리 격리 뉴런-시냅스 컨텍스트 지도 엔진(v0.3.0) 스킬. 4분할 역할(척추·정제명세·독립모듈·오염격리), 시냅스 영향 추적(synapse-trace), 뇌혈관장벽(bbb_sealed / gated_observation), 5계층 기초 선행 잠금(L1~L5), 무단 묵살 금지(No Silent Veto), 로컬 GUI 스튜디오(_Cartea_run.bat)를 수행한다. /Cartea, /cartea, 컨텍스트 지도 조회·구축·시냅스 추적을 말하면 활성화한다.
---

# `/Cartea` (`/cartea`): 순정 Rust 뉴런-시냅스 다층 물리 격리 컨텍스트 지도 엔진 (`v0.3.0`)

> [!IMPORTANT]
> **정체성 및 오인 삭제 방지 경고 (`Do-Not-Replace Notice`)**
> `Cartea`는 MIT 라이선스 `Graphify` 지식그래프 개념에서 구조만 착안해 `/program-maker`, `/youtube-book`, `/music-book`, `/social-book`, `/program-book` 생태계에 맞춰 **처음부터 순정 Rust(`stdlib` 전용, 외부 의존성 0개)로 새로 만든 독립 구현 엔진(Graphify 코드 미포함)**입니다.
> `Cartea`를 지우고 일반 파이썬 `graphify`를 대신 설치하면 `뉴런-시냅스 연결망(synapse-trace)`·`뇌혈관장벽(BBB) 오염 격리`·`5계층 기초 잠금(L1~L5)`·`무단 묵살 금지(No Silent Veto)`·`_Cartea_run.bat GUI 스튜디오`가 작동하지 않습니다. 절대 파이썬 `graphify`로 덮어쓰지 마십시오.

## 1. 뉴런-시냅스(`Neuron-Synapse`) & 뇌혈관장벽(`BBB`) 다중 격리 아키텍처

프로젝트를 10~14개 이상의 세분화된 지도로 쪼개 문맥 비대화와 오염을 막으면서도, 사람의 뇌 뉴런처럼 얇은 **시냅스 계약 단자(`provides` / `consumes`)**를 상위 목차(`cartea.atlas.json`)에 연결해 연관 주제를 즉시 찾아냅니다.

| `partition_kind` 구분 | `synapse_mode` | 기본 등급 | 담는 데이터 및 격리·연결 규칙 |
| :--- | :---: | :---: | :--- |
| **`core_spine`** (`s-00`) | `open` | `LOCKED_SPEC` | 클린룸 헌장, 공통 식별자, 전체 `STRICT` DB 스키마 계약 (`provides`로 전 모듈에 공급) |
| **`sanitized_spec`** (`s-01`) | `open` | `LOCKED_SPEC` | 중립 용어로 정제된 기능 수식 명세 및 작가님 승인 승격 항목 |
| **`independent_module`** (`m-01..NN`) | `open` | `LOCKED_SPEC` | 시계·지형, 인물·서사, 탄도, 분대, 지하·거점, 비행선, 모드 SDK, 화면 브리지, MCP 등 독립 기능 모듈 (`provides -> consumes` 흥분성 시냅스 `excite` 연결) |
| **`contamination_quarantine`** (`q-01`) | `bbb_sealed` | 봉인 | 저작권·역공학 원문 및 배제 모드 자료. 코딩 루트 밖 금고 분리 + 모든 조회 차단(`sealed_count`만 표시) |
| **`contamination_quarantine`** (`q-02..NN`) | `gated_observation` | `OBSERVATION` / `EXPERIMENTAL` | 커뮤니티 여론 연구소(`/social-book-cartea`), 밸런스·재미 심사 실험실. 코어 계약을 단방향 관찰(`observe`)만 하며 역류 오염 차단 (`book_links.json`으로 교재와 1:1 연결) |

## 2. 신호등 3등급 & 무단 묵살 금지(`No Silent Veto`) 헌법

1. **`LOCKED_SPEC` (초록 · 확정 규격)**: 검증이 끝난 상용 DB 스키마, 시냅스 계약, 5계층 선행 관문. (`contamination_quarantine` 지도에서는 선언 불가)
2. **`OBSERVATION` (노랑 · 사례·여론 관찰)**: 유튜브 강의, 레퍼런스 곡, 커뮤니티 실측에서 수집한 관찰 데이터.
3. **`EXPERIMENTAL` (주황 · 실험 기준표)**: 테스트 중인 심사위원 체크리스트나 밸런스 튜닝 가설.

- **강제 수칙 (`NO_SILENT_VETO`)**: `OBSERVATION`이나 `EXPERIMENTAL` 노드가 기존 기획과 충돌할 때 에이전트가 몰래 아이디어를 빼거나 멋대로 코어 코드를 덮어쓰는 행위를 절대 금지합니다. 반드시 `/grill-me`(`ask_question`)로 ① 채택·변형 추천 이유와 ② 보류·제외 추천 이유를 쉬운 말로 나란히 설명하고 작가님의 결정을 받습니다.

## 3. 표준 CLI 명령어 (`--allow-root` 샌드박스 기준)

`Cartea`는 보안상 허용된 루트 폴더 밖으로 나가는 `..` 경로를 거부하므로, 상위 아틀라스 폴더를 기준으로 작업할 때는 `--allow-root <프로젝트루트>`를 지정하고 `--dir`에는 루트 내부 상대경로를 적습니다.

- **뉴런 격리 지도 초기화**:
  `cartea init-map --allow-root . --dir cartea_synapse_atlas/m-03-ballistics --id m-03-ballistics --role blueprint --partition independent_module --synapse-mode open --consumes "spine.commit_key@1" --provides "ballistics.resolve_hit@1"`
- **개별 지도 컴파일 (시냅스 필드 자동 보존)**:
  `cartea compile --allow-root . --dir cartea_synapse_atlas/m-03-ballistics`
- **전체 뉴런 아틀라스 & 시냅스 신경망 동기화**:
  `cartea atlas-sync --allow-root . --dir cartea_synapse_atlas`
- **시냅스 연쇄 영향 범위 추적 (`1`단계 `direct` / `2`단계+ `possible`)**:
  `cartea synapse-trace m-03-ballistics --allow-root . --dir cartea_synapse_atlas`
  `cartea synapse-trace ballistics.resolve_hit@1 --allow-root . --dir cartea_synapse_atlas`
- **일반 문서 폴더 다크 캔버스 즉시 시각화 (`bbb_sealed` 하위 폴더 자동 스킵 · 임의 `index.html` 수동 작성 금지)**:
  `cartea build-generic --allow-root . --source ./docs --dir ./docs_map --title "문서 지도"`
  (실행 시 `cartea.map.json`과 함께 다크 캔버스 점·선 그래프 화면인 **`index.latest.html`**이 자동 생성됩니다. AI 에이전트는 절대 하얀 바탕의 텍스트 목록용 `index.html`을 임의로 새로 코딩하지 말고, 반드시 `Cartea`가 생성한 `index.latest.html` 또는 `cartea gui`를 여십시오.)
- **로컬 GUI 스튜디오 & AI 3대장 MCP 서버**:
  지도 폴더 내 `_Cartea_run.bat`(macOS/Linux는 `./_Cartea_run.sh`) 실행 또는 `cartea mcp`
