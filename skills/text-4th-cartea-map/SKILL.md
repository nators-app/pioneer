---
name: text-4th-cartea-map
description: /text-book-cartea 전용 4단계 Cartea v0.3.0 뉴런-시냅스 지도 컴파일 및 book_links.json 양방향 해시 결속 스킬. 완성된 다중 장·절 텍스트 교재에서 정량 슬롯과 시냅스 연결을 추출해 물리 격리 지도를 구축한다(-book-notion 실행 시에는 호출하지 않음).
---

# `/text-4th-cartea-map`: 4단계 다중 장·절 교재의 `Cartea v0.3.0` 지도 구축 & `book_links.json` 동기화 스킬

3단계(`/text-3rd-chapter-set`)에서 완성된 다중 장·절 텍스트 교재를 **`Cartea v0.3.0` 뉴런-시냅스 지식 지도**로 컴파일하고, 교재의 각 장·절과 지도 노드를 `SHA-256` 해시 기반 `book_links.json`으로 1:1 양방향 결속하는 4단계 스킬이다.

> [!NOTE]
> 본 스킬은 **`/text-book-cartea` 전용 단계**다. `Cartea` 지도 구축 없이 노션에만 교재를 수록하는 **`/text-book-notion` 작업에서는 이 단계를 실행하지 않는다.**

## 1. 4단계 표준 실행 절차

1. **`SHA-256` 증분 스캔 (`Idempotent Delta Scan`)**:
   - 대상 격리 지도 폴더(기본값: `cartea_synapse_atlas/q-04-textbook-study-archive`) 내 `./_builtin_sources/ingested_uploads.json`과 원문 권·장·절 해시를 대조해 신규·변경 장만 선별한다.
2. **장·절 정량 슬롯 추출 및 권한 등급 부여**:
   - 긴 줄글이나 SVG Base64 데이터를 지도 노드에 통째로 넣지 않고, 각 장(`CH01`..)과 하위 절(`CH01_S01`..)의 핵심 명제, 수식·표 식별자, 연결 모듈 시냅스 단자(`consumes`)만 `slots.builtin.json`에 정량화한다.
   - 외부 서적·강의 관찰 교재는 `authority_tier: "OBSERVATION"`(`gated_observation`)으로 고정해 코어 설계(`LOCKED_SPEC`) 오염을 차단한다.
3. **`Cartea v0.3.0` 컴파일 및 아틀라스 동기화**:
   - `cartea compile --allow-root <프로젝트루트> --dir cartea_synapse_atlas/q-04-textbook-study-archive`
   - `cartea atlas-sync --allow-root <프로젝트루트> --dir cartea_synapse_atlas`
   - 일반 마크다운·절 폴더의 즉시 시각화가 필요하면 `cartea build-generic --allow-root <프로젝트루트> --source <교재폴더> --dir <지도폴더> --title "<교재제목>"`으로 `index.latest.html` 다크 캔버스와 `_Cartea_run.bat`을 생성한다.
4. **양방향 링크(`book_links.json`) 잠금 및 `No Silent Veto` 브리핑**:
   - 교재 각 장·절(`data-cartea-node`, `<!-- cartea-node: ... -->`)과 지도 노드 `SHA-256` 해시를 `book_links.json`에 기록하고, 우리 프로젝트에 접목할 만한 신규 통찰이나 충돌 지점은 `/grill-me`로 찬반 이유를 정리해 보고한다.
