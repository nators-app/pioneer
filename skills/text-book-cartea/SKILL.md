---
name: text-book-cartea
description: 강의록·기술 문서·장/절/권/시리즈로 구성된 책 원문을 장별로 분석해 글자 편집 가능한 1920x1080 SVG 나노바나나 4컷 만화, 중학생 눈높이 4줄 요약(줄당 8~12단어 이하), 클릭 진입형 별도 절 세션으로 이루어진 다중 장·절 교재를 만들고 Cartea v0.3.0 뉴런-시냅스 지식 지도로 구축하며 마지막 단계로 /korean-tech-prose 컴퓨터 외래어 표기 검수를 수행하는 스킬. /text-book-cartea, /TEXT-BOOK-CARTEA, 텍스트 교재 및 Cartea 지도 구축을 말하면 활성화한다.
---

# `/text-book-cartea` (`/TEXT-BOOK-CARTEA`): 다중 장·절 텍스트 교재 편찬 & `Cartea v0.3.0` 뉴런-시냅스 지도 빌더

텍스트 기반의 강의록, 기술 문서, 또는 **시리즈 · 권 · 장 · 절**로 구성된 책 원문을 장(Chapter)별로 해부하여 **`[제목 - 글자 편집 가능한 1920x1080 SVG 나노바나나 4컷 만화 - 줄당 8~12단어 이하 중학생 눈높이 4줄 요약 - 클릭 진입형 별도 절 세션]`** 세트로 이루어진 교재를 편찬하고, 이를 **`Cartea v0.3.0` 물리 격리 지식 지도(`q-04-textbook-study-archive` 또는 도메인 지정 지도)와 `book_links.json`으로 1:1 양방향 연결**하는 메인 교재·지도 구축 스킬이다.

> [!IMPORTANT]
> **`-cartea`와 `-notion`의 역할 분리**
> - 교재를 로컬 파일(`HTML`/`MD` + `.svg`)로 편찬하면서 **`Cartea` 지식 지도까지 구축·동기화**할 때는 본 스킬(`/text-book-cartea`)을 실행한다.
> - **`Cartea` 지도를 구축하지 않고** 완성된 장·절 교재를 첨부된 노션 페이지에만 정리·저장할 때는 형제 가지 스킬인 **`/text-book-notion`**을 사용한다.
> - `Cartea v0.3.0`은 Graphify(MIT)에서 구조만 착안해 순정 Rust(`stdlib` 전용, 외부 라이브러리 0개)로 새로 만든 독립 엔진이므로 파이썬 `graphify`로 덮어쓰지 않는다.

## 1. 착수 게이트: 뇌혈관장벽(`BBB`) 지도 격리 및 권·시리즈 범위 확인

1. **원문 성격에 따른 물리 격리 지도 선택 (`/social-book-cartea` 동일 규율)**:
   - 외부 강의·교양 서적·참고 문헌을 학습 교재로 정리한 자료는 코어 개발 코드(`s-*`, `m-*`)를 덮어쓰지 않도록 `partition_kind: "contamination_quarantine"`, `synapse_mode: "gated_observation"`, 기본 등급 `OBSERVATION`이 적용된 **`q-04-textbook-study-archive`** 격리 폴더에 적재한다.
   - 아직 격리 지도가 없으면 아래 명령으로 초기화한다:
     `cartea init-map --allow-root <프로젝트루트> --dir cartea_synapse_atlas/q-04-textbook-study-archive --id q-04-textbook-study-archive --role textbook_archive --partition contamination_quarantine --synapse-mode gated_observation --vectors "authority_confusion,context_bloat"`
   - 이미 폴더에 여러 권·여러 강의 원문이 쌓여 있을 때는 `./_builtin_sources/ingested_uploads.json`의 `SHA-256` 해시와 대조하여 새로 추가·변경된 장만 증분 처리한다.

## 2. 단계별 세부 스킬 실행 파이프라인 (1단계 ~ 5단계)

본 스킬은 아래 5개의 단계별 세부 스킬을 순서대로 호출·참조하여 교재 제작부터 `Cartea` 지도 컴파일, 최종 컴퓨터 외래어 표기 검수까지 일관되게 완수한다.

1. **1단계: 권·시리즈·장·절 구조 분해 (`/text-1st-structure`)**:
   - 원문 텍스트를 권(`Volume`) · 시리즈(`Series`) · 장(`Chapter`) · 절(`Section`) 단위로 나누고, 각 장의 핵심 줄거리 4장면과 클릭해서 들어가는 별도 상세 절(`2~4`개 하위 세션: 심화 원리, 수식, 비교표, 실습 코드)을 `chapter_manifest.json`으로 설계한다.
2. **2단계: 글자 편집 가능한 `1920x1080` SVG 나노바나나 4컷 만화 제작 (`/text-2nd-svg-comic`)**:
   - 장마다 나노바나나(`image-generator`)로 글자가 박혀 있지 않은 `16:9` 2×2 4컷 배경 일러스트를 생성하고, `viewBox="0 0 1920 1080"` 단독 `.svg` 파일 안에 벡터 말풍선과 `<text>` 한글 대사를 얹어 언제든 텍스트 편집기로 글자를 고칠 수 있는 `ch0N_comic_1920x1080.svg`를 완성한다.
3. **3단계: 장 세트(`제목 + SVG 4컷 + 4줄 요약 + 클릭형 절`) 교재 조립 (`/text-3rd-chapter-set`)**:
   - 각 장을 ① 장 제목, ② `1920x1080` 편집형 SVG 4컷 만화, ③ **1줄당 8~12단어(어절) 이하 · 중학생 눈높이 4줄 요약**, ④ 클릭하면 별도 세션으로 열리는 하위 절 카드(노션 `/page` 방식의 클릭 진입형 독립 뷰/하위 문서)로 집필하고 단어 수 검증 스크립트를 통과시킨다.
4. **4단계: `Cartea v0.3.0` 뉴런-시냅스 지도 컴파일 및 `book_links.json` 결속 (`/text-4th-cartea-map`)**:
   - 각 장·절에서 정량 핵심 개념 슬롯과 시냅스 관찰 단자(`consumes`)를 추출해 `cartea compile` 및 `cartea atlas-sync`를 실행하고, 교재 각 장·절의 `data-cartea-node` / `<!-- cartea-node: ... -->` 식별자와 지도 노드의 `SHA-256` 해시를 `book_links.json`에 1:1로 기록한다.
   - 기존 프로젝트 규칙과 충돌하거나 새로 채택할 만한 개념이 발견되면 무단 묵살(`Silent Veto`) 없이 `/grill-me`로 찬반 이유를 보고한다.
5. **5단계(최종 필수 게이트): 컴퓨터 파생 외래어 무번역 한글 치환 및 맞춤법 검수 (`/korean-tech-prose`)**:
   - `/humanizer`로 AI 투의 과장 문장을 정리한 직후, 맨 마지막 단계로 반드시 **`/korean-tech-prose`**(`audit_korean_tech_prose.py`)를 실행한다.
   - 컴퓨터·AI 용어에서 파생된 외래어(`트랜스포머`, `토큰`, `토크나이저`, `컨텍스트`, `어텐션`, `임베딩`, `벡터`, `파라미터`, `레이어`, `드롭아웃`, `인코더`, `디코더`, `캐시`, `프롬프트`, `버전`, `이미지`, `인터페이스`, `렌더링`, `브랜치`, `커밋`, `노드`, `시냅스` 등)는 사전적 한자어나 순우리말로 억지 번역하지 않고 그대로 한글 외래어 표기로 유지하며, `pioneer-sec-audit` 보안 감사 `0건(PASS)` 확인 후 출고한다.
