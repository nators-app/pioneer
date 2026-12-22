---
name: program-book-cartea
description: 프로그램 개발 프로젝트의 PRD·DB 스키마·GDD·역공학 정제본·교차검증·보안 감사 문서들을 스캔하여, 내용 오염 의심 카테고리(q-* 뇌혈관장벽 격리)와 열람 가능·독립 기능 모듈(s-* 척추 및 m-* 뉴런 모듈)로 물리 격리 폴더를 나누고 Cartea v0.3.0 시냅스 신경망 지도를 일괄 구축하는 배치 스킬. /program-book-cartea, /PROGRAM-BOOK-CARTEA, 프로그램 개발 지도 분리 구축을 말하면 활성화한다.
---

# `/program-book-cartea` (`/PROGRAM-BOOK-CARTEA`): 프로그램 개발 문서의 뉴런-시냅스 물리 격리 & `Cartea v0.3.0` 일괄 지도 빌더

개별 아키텍처 교재를 집필하는 `/program-book`과 짝을 이루는 배치 스킬이다. **프로그램 개발 폴더에 모인 기획서(`PRD`), 데이터베이스 명세(`DB`), 시스템 수식(`GDD`), 역공학 분석물, 커뮤니티 동향, 밸런스 실험 기록을 전수 진단하여 ① 접촉 시 문맥 오염을 일으키는 격리 대상(`q-*`)과 ② 마일스톤별로 열람 가능하면서 독립 기능하는 모듈(`s-*`, `m-*`)로 물리 격리 폴더를 나누고, `Cartea v0.3.0` 뉴런-시냅스 신경망(`cartea.atlas.json` + `synapse-trace`)을 한 번에 구축**한다.

## 1. 착수 게이트: 프로그램 개발 4분할(`partition_kind`) & 뇌혈관장벽(`BBB`) 설계

프로그램 문서를 한 지도에 몰아넣지 않고 반드시 아래 4가지 뉴런 역할로 분리한다(새 프로젝트에서 경계가 모호할 때는 `/grill-me`로 작가님께 확인).

1. **`core_spine` (`s-00`, `synapse_mode: open`, `LOCKED_SPEC`)**:
   - 클린룸·라이선스 헌장, 핵심 PRD, 전 모듈 공통 식별자·정렬 키, 전체 `STRICT` DB 스키마 계약.
2. **`sanitized_spec` (`s-01`, `synapse_mode: open`, `LOCKED_SPEC`)**:
   - 외부 코드·고유명사를 100% 제거한 순수 수식·상태 전이 기능 계약 및 작가님 승인을 거쳐 승격된 기획 명세.
3. **`independent_module` (`m-01 ~ m-NN`, `synapse_mode: open`, `LOCKED_SPEC`)**:
   - 각각 독립된 폴더와 명확한 입출력 시냅스 포트(`provides` / `consumes`, 형식: `<domain>.<signal>@<ver>`)만 선언하여 내부 구현 문서를 섞지 않고도 연쇄 영향 추적(`cartea synapse-trace`)이 가능한 기능 모듈들.
4. **`contamination_quarantine` (`q-01 ~ q-NN`, 오염 방화벽 격리함)**:
   - `q-01` (외부 바이너리 역공학 원문·비영리/전염성 배제 모드 자료): **코딩 작업 루트 밖 별도 금고 폴더로 물리 분리**하고 아틀라스에는 `synapse_mode: "bbb_sealed"` 봉인 스텁만 두어 코딩 세션의 열람과 시냅스 연결을 100% 차단한다.
   - `q-02` (커뮤니티 동향 교재) · `q-03` (밸런스·AI 가중치 실험): `synapse_mode: "gated_observation"`(`OBSERVATION` / `EXPERIMENTAL`)으로 격리하여 단방향 관찰만 허용하고 코어 모듈로의 역류 오염을 막는다(`No Silent Veto`).

## 2. 5단계 독립 배치 실행 절차

1. **오염 위험 감사 및 정제(`Sanitization`) 점검**:
   - `s-*`와 `m-*`에 들어갈 필독 문서에 외부 원본 전용 클래스 식별자나 폐기된 구 코드명이 남아 있지 않은지 점검해 중립 용어로 정제하고, 원본 역공학 원문은 코딩 루트 외부 `q-01` 금고로 분리한다(기존 파일은 삭제 대신 `_Old/` 보관).
2. **N개 물리 격리 도메인 폴더 및 `Cartea v0.3.0` 뉴런 초기화**:
   - 각 뉴런별로 `isolated_domains/<map_id>/`와 `cartea_synapse_atlas/<map_id>/`를 만들고 `cartea init-map --partition <kind> --synapse-mode <mode> --provides "..." --consumes "..."`로 시냅스 포트를 등록한다.
3. **정량 테이블·슬롯 추출 및 일괄 컴파일 (`Idempotent Compile`)**:
   - 긴 산문 대신 모듈별 핵심 테이블, 불변식, 검증 게이트만 `schema.builtin.json`과 `slots.builtin.json`에 정량화하고 `cartea compile`을 실행한다(재컴파일 시에도 시냅스 계약 필드는 자동 보존됨).
4. **시냅스 신경망 동기화 및 연쇄 영향 검증 (`atlas-sync` & `synapse-trace`)**:
   - `cartea atlas-sync --allow-root <루트> --dir cartea_synapse_atlas`를 실행해 `DUP_PROVIDER`, `MODE_VIOLATION`, `DANGLING_CONSUME`, `CYCLE` 진단 오류가 `0건`이고 `sealed_count`가 정확한지 검증한다.
   - 핵심 모듈에 대해 `cartea synapse-trace <map_id>`를 실행해 `1`단계 직접 자극(`direct`)과 `2`단계 이상 연쇄 자극(`possible`) 모듈들이 누락 없이 연결되는지 확인한다.
5. **문서화 · 한국어 컴퓨터 외래어 최종 검수(`/korean-tech-prose`) · 보안 감사**:
   - 지도 구분 안내 문서 및 연결 교재(`book_links.json`)가 있으면 `/korean-tech-prose` 검수(한국어 맞춤법 + `버전`, `이미지`, `엔진`, `프레임워크`, `인터페이스`, `스레드`, `브랜치`, `데이터베이스`, `스키마`, `노드`, `시냅스` 등 컴퓨터 외래어 원형 보존)와 `pioneer-sec-audit` 스캔(`0건 PASS`)을 거쳐 완료한다.
