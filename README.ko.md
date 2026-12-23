# Pioneer: Rust 9단계 보안 개발 · Cartea v0.3.0 뉴런-시냅스 지도 · 48종 AI 크루 스킬 모음

언어 선택: [English](README.md) | **한국어** | [日本語](README.ja.md) | [Deutsch](README.de.md)

[![License: MIT](https://img.shields.io/badge/License-MIT-1E7A56.svg)](LICENSE)
[![Language: Pure Rust](https://img.shields.io/badge/Engine-Pure_Rust_Stdlib-1F1B16.svg)](scanner/Cargo.toml)
[![Context Map: Cartea v0.3.0](https://img.shields.io/badge/Context_Map-Cartea_v0.3.0_(Neuron_Synapse_Pure_Rust)-0D9488.svg)](cartea/engine_rust/Cargo.toml)
[![Live Demo: GitHub Pages](https://img.shields.io/badge/Live_Demo-GitHub_Pages-B76E14.svg)](https://nators-app.github.io/pioneer/)

Pioneer(파이오니어)는 Antigravity(제미나이), Claude Code(클로드), OpenAI Codex/GPT에서 함께 쓸 수 있는 AI 작업 스킬 48종과 Rust 개발 도구 모음입니다. 항해에 비유하면 `Pioneer`는 배이고, 핵심 본체인 `Cartea`(카르테아)는 배의 중심에서 길을 잡아 주는 뉴런-시냅스 해도(지식 지도 엔진)이며, 48종의 스킬은 그 지도를 보고 게임·프로그램 보안 개발, 텍스트·단행본 장·절 교재화 및 편집형 SVG 4컷 만화 제작, 커뮤니티 여론 연구 교재 제작, 유튜브 영상 교재 제작, 레퍼런스 기반 AI 음악·전자책 제작, 노션(`/page`) 출판과 한국어 외래어·맞춤법 최종 검수를 나눠 맡는 크루(선원)입니다. 모든 스킬과 코드는 직접 제작해 MIT 라이선스로 공개했으며, 포함된 Rust 프로그램들은 외부 라이브러리를 하나도 쓰지 않고 기본 기능(`stdlib`)만으로 만들었습니다.

## 시연 자료 및 라이브 배포 링크 (설치 없이 브라우저에서 바로 체험)

- **라이브 웹 시연 배포 주소 (GitHub Pages)**: https://nators-app.github.io/pioneer/
  - 시연 1 (`Cartea Studio v0.2.0` 지식 지도 탐색기): https://nators-app.github.io/pioneer/cartea-studio.html
  - 시연 2 (5계층 기초 선행 OX 개발 진척도 보드): https://nators-app.github.io/pioneer/ox-checklist.html
  - 시연 3 (`/youtube-book` 듀얼 스위치 인터랙티브 본교재): https://nators-app.github.io/pioneer/dual-switch-book.html
- **프로젝트 핵심 문서 바로가기**: [제품 요구사항 정의서 (PRD.md)](PRD.md) | [개발 회고록 (retrospective.md)](retrospective.md) | [새 컴퓨터 자동 설치 지침 (AI_SETUP_GUIDE.md)](AI_SETUP_GUIDE.md) | [뉴런-시냅스 지도 구분 설계서](docs/CARTEA_PROGRAM_MAP_PARTITIONING_GUIDE.md) | [메인 스킬 담당자 반영 가이드](docs/MAIN_SKILL_MAINTAINER_HANDOVER.md) | [실전 10대 개선 보고서](docs/PIONEER_IMPROVEMENT_REPORT_FROM_STRATAARK.md)

### 실제 구동 화면 미리보기

1) `Cartea Studio v0.2.0` 로컬 지식 지도 탐색기 (114개 노드 · 288개 연결 · `SHA-256` 해시 검증 및 영향 범위 추적)

<img src="docs/assets/demo-cartea-studio.png" width="100%" alt="Cartea Studio v0.2.0 지식 지도 화면">

2) 비개발자의 '그래픽 우선 개발 실패'를 막아 주는 5계층 기초 선행 OX 개발 진척도 보드

<img src="docs/assets/demo-ox-checklist.png" width="100%" alt="5계층 기초 선행 OX 개발 진척도 보드">

3) `[원본 영상 실측 <-> 나노바나나 재구축]` 스위치 전환이 달린 단일 HTML 인터랙티브 교재

<img src="docs/assets/demo-dual-switch.png" width="100%" alt="듀얼 스위치 인터랙티브 교재 화면">

## 1. Cartea(카르테아)란 무엇이고 왜 필요한가요?

AI와 함께 게임, 프로그램, 전자책, 음악 프로젝트를 진행하다 보면 기획서, 캐릭터 설정, 아이템 수치표, 강의 요약, 작곡 테이크 기록 파일이 수십 개에서 수백 개로 늘어납니다. 이때 정리가 안 된 폴더를 AI에게 그대로 읽히면 세 가지 문제가 자주 생깁니다.

1. AI에게 한 번에 읽힐 수 있는 글자 수(토큰)에는 한계가 있어서, 당장 코드 한 곳만 고치면 되는데도 상관없는 문서 수백 개를 매번 읽느라 속도가 느려지고 사용량이 금방 찹니다.
2. 문서가 많아질수록 AI가 앞선 규칙을 깜빡합니다. 예를 들어 아이템 가격표를 고쳤는데, 그 표를 가져다 쓰는 상점 화면이나 퀘스트 보상 코드를 같이 고치지 않아 버그가 납니다.
3. 아직 확정되지 않은 아이디어 메모나 초벌 실험 기록을 실제 설계서와 같은 폴더에 섞어 두면, AI가 실험용 메모를 확정된 규칙으로 착각해 엉뚱한 결과물을 만듭니다.

`Cartea`(카르테아, 루마니아어로 '책'이라는 뜻)는 이런 문제를 막기 위해 내 컴퓨터 안의 수많은 문서들이 서로 어떻게 연결되어 있는지를 지하철 노선도처럼 한 장의 지도로 정리해 주는 프로그램입니다.

### Cartea를 쓰면 좋은 점

- AI가 문서 수백 개를 처음부터 다 뒤지지 않고 `Cartea` 지도 파일을 먼저 확인해, 지금 작업에 꼭 필요한 문서와 규칙만 골라 읽습니다.
- 특정 데이터를 고칠 때 그 데이터와 연결된 다른 문서나 기능이 무엇인지 줄줄이 따라가며 찾아 주므로(영향 범위 추적), 연관된 부분을 빼먹는 실수가 줄어듭니다.
- 코딩 경험이 적은 사람이 AI로 게임을 만들 때 흔히 데이터 설계도 없이 화려한 그래픽 화면부터 만들다 실패하곤 합니다. `Cartea`는 기초 기획과 데이터 구조 단계가 먼저 채워졌는지 확인해 개발 순서가 무너지지 않게 잡아 줍니다.
- '게임 설계 지도(`map-01`)', '재미 심사 실험 지도(`map-02`)', '음악 작곡 설계 지도(`map-03`)'처럼 주제별로 폴더를 완전히 나눠 지도를 따로 관리합니다. 실험 단계의 메모가 실제 개발 지도에 섞이거나, AI가 작가의 허락 없이 기존 기획을 임의로 빼버리는 일(`No Silent Veto`, 3단계 권한 등급)을 막아 줍니다.
- 파이썬이나 Node.js 같은 별도 실행 환경을 깔 필요가 없는 단일 실행 파일입니다. 인터넷 연결 없이 내 컴퓨터 안에서만 돌아가므로 내 기획 문서가 외부 서버로 전송되지 않습니다.

### 내 컴퓨터에서 실제로 쓰이는 3가지 방법

1. 웹 브라우저 화면(WebUI)으로 직접 보기: 지도 폴더 안의 `_Cartea_run.bat` 파일을 더블클릭하면 내 컴퓨터에서만 접속되는 로컬 웹 화면이 열립니다. 문서들이 점(노드)과 선(링크)으로 연결된 모습을 눈으로 볼 수 있고, 새 문서가 쌓였을 때 화면에서 재구축 버튼을 누르면 진행률(`%`)이 올라가며 지도가 최신 상태로 업데이트됩니다. 로컬 서버를 켜지 않고 저장된 화면만 바로 보고 싶을 때는 `index.latest.html` 파일을 열면 됩니다.
2. AI 코딩 도구가 백그라운드에서 자동으로 읽기: 제미나이나 클로드에게 `/program-maker`, `/youtube-book`, `/music-book` 작업을 맡기면 AI가 터미널 명령어(CLI)나 MCP 연결로 `Cartea` 지도를 스스로 조회합니다. 사람이 매번 "어느 폴더의 몇 번 문서를 참고해"라고 일일이 알려 주지 않아도 AI가 지도에서 연결된 규칙을 찾아 작업합니다.
3. 다른 프로그램의 분석 엔진으로 끼워 넣어 쓰기: 화면이나 웹 서버 기능 없이 지도 데이터 파일만 빠르게 뽑아내야 할 때는 단독 버전인 `cartea-standalone.exe`를 사용합니다. 문서가 모인 폴더 하나를 지정해 실행하면, 그 안의 파일들을 읽어 연결 지도 파일(`cartea.map.json`) 하나만 만들고 즉시 종료됩니다.

> [!IMPORTANT]
> **파이썬 `graphify`로 덮어쓰지 마세요**
> 오픈소스 중에는 코드와 문서의 연결 관계를 묶어 주는 파이썬 도구인 [Graphify](https://github.com/Graphify-Labs/graphify)(MIT 라이선스)가 있습니다. `Cartea`는 그 아이디어에서 영감을 얻어 우리가 쓰는 게임 기획·영상 교재·음악 전자책 제작 방식에 맞게 Rust 기본 기능(`stdlib`)만으로 처음부터 새로 만든 별개의 프로그램이며, Graphify 코드는 한 줄도 들어 있지 않습니다.
> 만약 AI나 사용자가 이름을 헷갈려 `Cartea`를 지우고 파이썬용 `graphify`를 대신 설치하면 `/program-maker`, `/youtube-book`, `/music-book`의 지도 연동이 작동하지 않으니 그대로 유지해 주세요.

## 2. 전체 크루 스킬 구조 (자체 제작 48종 + 외부 오픈소스 4종)

```text
[기본 진행 규칙 & 마감 문장 검수]
 ├─ /grill-me          (작업 시작 전 빈틈 점검 · 선택지마다 추천 이유를 쉽게 설명하고 질문)
 ├─ /goal              (빌드 · 보안 검사 · 브라우저 화면 확인까지 중간에 멈추지 않고 실행)
 └─ /korean-tech-prose (교재·문서 출고 직전 한국어 맞춤법 교정 + 버전·이미지·토큰 등 컴퓨터 외래어 억지 번역 방지) [자체 제작 · MIT]
      │
      ├──► [중심 본체: 뉴런-시냅스 다중 폴더 분리 지식 지도 엔진]
      │      └─ /Cartea                       (v0.3.0: 뉴런-시냅스 영향 추적 · 뇌혈관장벽 BBB 오염 격리 엔진)        [자체 제작 · MIT]
      │
      ├──► [축 A: 유튜브 영상 교재 제작 · 채널 분석 · 게임 재미 검증 (12종)]
      │      ├─ /youtube-book                 (영상 1편 -> 화면 전환 스위치가 달린 HTML 교재 + 기획 문서 4종 생성)   [자체 제작 · MIT]
      │      ├─ /youtube-book-Cartea          (미반영 강의·동향·장부 자료를 모아 해당 주제 지도에 한꺼번에 반영)     [자체 제작 · MIT]
      │      ├─ /youtube-book-notion          (Cartea 지도 미구축 · 완성된 강의 교재를 노션에 4컷+4줄요약+/page 수록)[자체 제작 · MIT]
      │      ├─ 화면 디자인 · 문장 다듬기 (AI 티 나는 표현 제거)
      │      │   ├─ /youtube-ui-pro           (유튜브 카드뉴스 · 화면 레이아웃 정리)                                 [자체 제작 · MIT]
      │      │   ├─ /unslop                   (외부 오픈소스: github.com/heydamir/unslop)                            [CC-BY-4.0]
      │      │   └─ /humanizer                (외부 오픈소스: github.com/blader/humanizer)                           [MIT]
      │      ├─ 유튜브 기획 통합 명령어
      │      │   └─ /youtube-prd              (평소 말하듯 적으면 1·2·3번 중 알맞은 작업을 자동 실행하거나 질문)     [자체 제작 · MIT]
      │      │       ├─ [1] 유튜브 16:9 가로 영상 1편 제작 (+ intake / cast-world / story-cut / global-audit)        [자체 제작 · MIT]
      │      │       ├─ [2] /youtube-prd-channel   (4개국 급성장 채널 분석 & 100문항 OX 체크리스트)                  [자체 제작 · MIT]
      │      │       └─ [3] /youtube-prd-checklist (6가지 흥행 감각 & 8명의 심사위원 40문항 OX 재미 평가)            [자체 제작 · MIT]
      │      └─ 리버스 엔지니어링 (기존 영상 · 웹페이지 · 프로그램 구조 역분석)
      │          ├─ /reverse-engineer-anything (외부 오픈소스: github.com/morluto/rea)                               [MIT]
      │          ├─ /rea-video                 (외부 오픈소스: github.com/JuneYaooo/rea-video)                       [Apache-2.0]
      │          └─ /website-rea-reverse-engineer (웹페이지 레이아웃 · 코드 구조 역분석)                             [자체 제작 · MIT]
      │
      ├──► [축 B: 레퍼런스 실측 AI 음악 작곡 · 통합 전자책 사전 · 음악 지도 (11종)]
      │      ├─ /music-book                   (레퍼런스 곡 실측 -> Suno 완성곡 v1.0.00 + 3부작 HTML 전자책 총괄)     [자체 제작 · MIT]
      │      ├─ /music-book-Cartea            (미반영 작곡 테이크·9종 스템 로그·음수율 노트를 음악 지도에 일괄 반영) [자체 제작 · MIT]
      │      ├─ /music-book-notion            (Cartea 지도 미구축 · 음악 교재를 노션에 4컷+4줄요약+/page 절로 저장)  [자체 제작 · MIT]
      │      └─ 1단계~8단계 순차 실행 및 부분 수정 시 해당 단계로 바로 되돌아가기
      │          ├─ 1~4단계: /music-1st-analysis · /music-2nd-structure · /music-3rd-material · /music-4th-lyrics    [자체 제작 · MIT]
      │          └─ 5~8단계: /music-5th-roughmix · /music-6th-rebalance · /music-7th-ebook · /music-8th-cartea       [자체 제작 · MIT]
      │
      ├──► [축 C: Rust 9단계 보안 중심 프로그램 개발 & 프로그램 개발 교재·시냅스 지도 (13종)]
      │      ├─ /program-maker                (모든 단계에서 해킹 방어 점검을 통과해야 다음 단계로 넘어가는 총괄)    [자체 제작 · MIT]
      │      ├─ /program-book                 (확정된 척추 s-* · 모듈 m-* 기반 데이터 연동 3부작 아키텍처 교재 집필) [자체 제작 · MIT]
      │      ├─ /program-book-Cartea          (개발 문서를 오염 격리 q-* 와 뉴런-시냅스 모듈 m-* 지도로 일괄 구축)   [자체 제작 · MIT]
      │      ├─ /program-book-notion          (Cartea 지도 미구축 · 아키텍처 교재를 노션에 4컷+4줄요약+/page로 저장) [자체 제작 · MIT]
      │      ├─ 1단계~9단계: /program-1st-personal ~ /program-9th-update                                             [자체 제작 · MIT]
      │      └─ 내장 보안 검사 도구: pioneer-sec-audit                                                               [자체 제작 · MIT]
      │
      ├──► [축 D: 유저 커뮤니티 여론 탐구 · 타 게임 결합 연구 교재 & 관찰 시냅스 지도 (3종)]
      │      ├─ /social-book                  (커뮤니티 반응 실측 -> 비식별 데이터셋 + 3부작 HTML/MD 연구 교재 집필) [자체 제작 · MIT]
      │      ├─ /social-book-Cartea           (미반영 커뮤니티·벤치마킹 자료를 q-02 관찰 시냅스 지도에 일괄 편입)    [자체 제작 · MIT]
      │      └─ /social-book-notion           (Cartea 지도 미구축 · 여론 연구 교재를 노션에 4컷+4줄요약+/page 저장)  [자체 제작 · MIT]
      │
      └──► [축 E: 텍스트·강의·단행본(권·시리즈·장·절) 교재화 & 편집형 SVG 4컷 · 노션 출판 (7종)]
             ├─ /text-book                    (텍스트·단행본 장·절 교재 편찬 총괄 · -cartea와 -notion 갈래 지휘)     [자체 제작 · MIT]
             ├─ /text-book-cartea             (다중 장·절 교재 제작 + q-04 관찰 시냅스 Cartea 지도 구축 + 외래어 검수)[자체 제작 · MIT]
             ├─ /text-book-notion             (Cartea 지도 미구축 · 첨부된 노션 페이지에 장별 SVG 4컷+4줄요약+/page) [자체 제작 · MIT]
             └─ 단계별 세부 스킬: /text-1st-structure · /text-2nd-svg-comic · /text-3rd-chapter-set · /text-4th-cartea-map [자체 제작 · MIT]
```

## 3. 저장소 폴더 구조 및 개편된 `Cartea v0.3.0` 뉴런-시냅스 지도 구조

```text
pioneer/
 ├─ PRD.md                         # 제품 요구사항 정의서 (10대 표준 항목 · 배경/목표/보안/검증 계획)
 ├─ retrospective.md               # 개발 회고록 (바이브코딩 실패 극복 · 보안 패치 · 편향 교정 기록)
 ├─ README.md / .ko / .ja / .de.md # 4개 국어 안내 문서 (시연 이미지 및 라이브 배포 링크 포함)
 ├─ AI_SETUP_GUIDE.md              # 새 컴퓨터 세팅용 AI 에이전트 무중복 설치 안내서
 ├─ install.ps1 / install.sh       # Windows · macOS · Linux 원클릭 설치 스크립트
 ├─ cartea/                        # 핵심 본체: Rust 뉴런-시냅스 지식 지도 엔진 (외부 라이브러리 0개)
 │   ├─ engine_rust/               # WebUI 스튜디오 · CLI(synapse-trace 포함) · MCP 통합 엔진 (cartea v0.3.0)
 │   └─ standalone_cli/            # 네트워크·화면 없는 터미널 전용 단독 버전 (cartea-standalone v0.2.0)
 ├─ scanner/                       # Git 전체 커밋 기록 비밀키·계정 경로 검사기 (pioneer-sec-audit)
 ├─ skills/                        # 48종 자체 제작 MIT 스킬 폴더
 │   ├─ cartea/                    # 뉴런-시냅스 지식 지도 조회·구축·오염 격리 관리 스킬 (1종)
 │   ├─ korean-tech-prose/         # 한국어 맞춤법 + 컴퓨터·AI 파생 외래어 원형 보존 최종 검수 스킬 (1종)
 │   ├─ text-book* · text-1st~4th/ # 텍스트·단행본 장·절 교재 · 편집형 SVG 4컷 · Cartea 지도 · 노션 수록 (7종)
 │   ├─ social-book · -cartea · -notion/   # 커뮤니티 여론 실측 교재 · q-02 지도화 · 노션 수록 (3종)
 │   ├─ program-book · -cartea · -notion/  # 아키텍처 교재 · 뉴런-시냅스 지도화 · 노션 수록 (3종)
 │   ├─ youtube-book* · youtube-*  # 영상 교재화 · 일괄 지도화 · 노션 수록(/youtube-book-notion) · 채널/재미 검증 (11종)
 │   ├─ website-rea-reverse-engineer/ # 웹페이지 구조 역분석 스킬 (1종)
 │   ├─ music-book* · music-1st~8th/  # 레퍼런스 실측 작곡 · 전자책 사전 · 지도화 · 노션 수록(/music-book-notion) (11종)
 │   └─ program-maker · program-1st~9th/ # Rust 9단계 보안 개발 스킬셋 (10종)
 ├─ templates/                     # 4대 기획 문서(PRD·GDD·ASSET·DB) 양식 · 6대 기획 검증 Rust 코드 · MCP 설정
 ├─ docs/                          # 라이브 시연 허브 · 뉴런-시냅스 지도 구분 설계서 · 메인 스킬 담당자 인수인계서
 └─ .github/workflows/security.yml # 푸시마다 모든 Rust 테스트 및 비밀키 이력 검사를 실행하는 자동 검증 파이프라인
```

### 개편된 프로젝트별 `Cartea v0.3.0` 뉴런-시냅스 폴더 배치 구조

지도를 10~14개 이상으로 세분화해 문맥 오염을 막으면서도, 뇌 뉴런의 시냅스처럼 얇은 계약 단자(`provides` / `consumes`)만으로 연관 모듈을 추적하는 표준 프로젝트 지도 폴더 구조입니다.

```text
<프로젝트_코딩_루트>/
 ├─ cartea_synapse_atlas/
 │   ├─ cartea.atlas.json                 # [상위 신경망 목차] 전체 지도 해시 + synapse_graph(excite/observe 간선) + sealed_count
 │   ├─ s-00-spine-contracts/             # [공통 척추 · open · LOCKED_SPEC] 헌장 · 공통 식별자 · STRICT DB 스키마 계약
 │   ├─ s-01-cleanroom-spec/              # [정제 명세 · open · LOCKED_SPEC] 중립 용어로 정제된 수식 명세 및 승인된 승격 규격
 │   ├─ m-01..m-09-<독립_기능_모듈>/      # [독립 뉴런 모듈 · open · LOCKED_SPEC] 시계·인물·탄도·분대·지하·비행선·모드SDK·UI·MCP
 │   ├─ q-01-external-rea-stub/           # [오염 격리 스텁 · bbb_sealed] 코딩 세션 조회·시냅스 차단 (원문은 코딩 루트 밖 금고 분리)
 │   ├─ q-02-social-community-trend-lab/  # [관찰 격리함 · gated_observation · OBSERVATION] 커뮤니티 연구 교재(book_links.json 연결)
 │   └─ q-03-balance-tuning-lab/          # [실험 격리함 · gated_observation · EXPERIMENTAL] 밸런스·AI 가중치 실험 (역류 오염 차단)
 └─ 03_커뮤니티_연구교재/
     ├─ 00_연구교재_V.0.1.00.html         # data-cartea-node / data-cartea-sha 로 지도 노드와 1:1 연결된 3부작 교재
     └─ 02_정량데이터셋_및_양방향링크/book_links.json
```

## 4. 포함된 Rust 프로그램 세부 스펙 (외부 라이브러리 0개 · 기본 `stdlib` 전용)

### 1) `cartea` 버전 0.3.0 (`cartea/engine_rust/`)

웹 브라우저 화면(WebUI), 터미널 명령어(CLI), AI 연결(MCP)을 모두 지원하는 메인 뉴런-시냅스 지식 지도 엔진입니다.

- **뉴런-시냅스(`Neuron-Synapse`) 영향 범위 추적 & 뇌혈관장벽(`BBB`) 격리 (`v0.3.0`)**: 프로젝트를 10~14개 이상의 작은 지도로 물리 격리하더라도 `cartea.anchor.json`(`cartea-anchor-v3`)의 `provides` / `consumes` 시냅스 단자를 통해 `cartea synapse-trace <지도ID|계약ID>` 한 줄로 `1`단계 직접 연관(`direct`)과 `2`단계 이상 연쇄 연관(`possible`) 모듈을 즉시 찾아냅니다. 저작권·역공학 격리함(`bbb_sealed`)과 관찰·실험 격리함(`gated_observation`)은 코어 규격(`LOCKED_SPEC`)으로의 역류 오염을 엔진 차원에서 차단합니다.

- **일반 문서·강의·코드 폴더 즉시 시각화 (`v0.2.1`)**: 게임 스키마가 없는 일반 마크다운(`.md`), 노트북(`.ipynb`), 텍스트·코드 폴더에서도 `cartea build-generic --source . --dir ./cartea_map --title "지도 제목"`(또는 `cartea gui`) 한 줄만 실행하면 `cartea.map.json`과 함께 다크 캔버스 점·선 그래프 화면인 **`index.latest.html`(`Cartea Studio`)**과 `_Cartea_run.bat`을 자동으로 만들어 줍니다. (AI가 별도의 임시 `index.html`을 수동으로 코딩할 필요가 없습니다.)

- 지정한 루트 폴더 밖으로 빠져나가는 상위 경로(`..`) 접근을 막고(`canonicalize` + `starts_with(allowed_root)`), 웹 주소창에 `?dir=`이나 `?source=`로 다른 폴더 경로를 넣는 요청도 거부합니다.
- 웹 화면은 내 컴퓨터(`127.0.0.1`, `localhost`)에서만 열립니다. 외부 웹사이트가 주소를 속여 내 컴퓨터의 로컬 서버에 몰래 접속하는 공격(DNS 리바인딩)을 막기 위해 `Host`와 `Origin` 주소·포트 번호가 일치하는지 검사하고, 운영체제 난수(`RandomState` + `SHA-256`)로 만든 일회용 보안 토큰을 확인합니다. 연결 하나가 멈춰도 전체 프로그램이 먹통이 되지 않도록 연결마다 읽기 제한 시간(3초)을 두어 따로 처리합니다.
- 만들어진 지도 파일(`graph.latest.json`, `cartea.atlas.json`) 안의 모든 문서와 노드마다 내용이 바뀌었는지 확인하는 고유값(`SHA-256` 해시)을 기록합니다.

### 2) `cartea-standalone` 버전 0.2.0 (`cartea/standalone_cli/`)

인터넷 연결 코드(`std::net`), 웹 서버(HTTP), 화면(GUI) 기능을 모두 빼고 터미널 명령어로만 동작하게 만든 윈도우·크로스플랫폼 단독 버전입니다. 지정한 루트 폴더 하나(예: `_Archive`) 안의 문서만 읽어서 문서 번호(`sheet_no`), 변경 확인용 `sha256` 해시값, 노드(`nodes`: `sheet`/`section`/`term`), 검색용 키워드(`aliases`), 노드 간 연결 정보(`edges`)가 담긴 지도 파일(`cartea.map.json`)을 만들고 바로 종료합니다.

### 3) `pioneer-sec-audit` (`scanner/`) & `episode-lab-rust` (`templates/gamebook_v0_0_02/`)

`pioneer-sec-audit`는 코드와 과거 Git 커밋 기록 전체를 검사해 API 비밀키나 컴퓨터 사용자 이름이 들어간 경로가 실수로 남지 않았는지 찾아냅니다. `episode-lab-rust`는 6가지 게임 기획 문서(SPEC)의 수치와 데이터 형식이 규칙에 맞는지 자동으로 점검합니다.

## 5. 새 컴퓨터에 한 번에 설치하기 및 라이선스 출처

터미널에 아래 명령어를 입력하거나, AI 코딩 도구에 이 저장소 주소를 주고 설치해 달라고 요청하면 됩니다. 이미 설치된 외부 스킬은 자동으로 건너뛰고, 없는 항목만 골라서 설치합니다.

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

### 라이선스 및 외부 오픈소스 출처

이 저장소에 들어 있는 모든 코드와 Rust 프로그램 4종(`pioneer-sec-audit`, `cartea`, `cartea-standalone`, `episode-lab-rust`), 자체 제작 스킬 37종은 [MIT 라이선스](LICENSE)(`Copyright (c) 2026 nators-app`)로 공개되어 있습니다.

아래 외부 오픈소스 스킬 4종은 라이선스를 깔끔하게 분리하기 위해 이 저장소에 파일을 직접 넣지 않았습니다. 설치할 때 `-WithExternal`(또는 `--with-external`) 옵션을 붙이면 아직 설치되지 않은 스킬만 각 공식 저장소에서 자동으로 다운로드합니다.

- `/reverse-engineer-anything`: https://github.com/morluto/rea (`MIT`)
- `/humanizer`: https://github.com/blader/humanizer (`MIT`, Siqi Chen)
- `/rea-video`: https://github.com/JuneYaooo/rea-video (`Apache-2.0`, JuneYaooo)
- `/unslop`: https://github.com/heydamir/unslop (`CC-BY-4.0`, Damir Sokolovsky `@heydamir`)

**감사의 말**: Cartea의 구조는 [Graphify](https://github.com/Graphify-Labs/graphify)(MIT 라이선스)에서 착안했습니다. Cartea는 Rust로 새로 만든 독립 프로그램이며, Graphify의 코드는 들어 있지 않습니다.
