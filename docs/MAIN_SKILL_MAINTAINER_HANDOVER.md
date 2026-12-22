# 메인 스킬 담당자 반영 가이드 (`MAIN_SKILL_MAINTAINER_HANDOVER.md`)

본 문서는 `feat/synaptic-cartea-social-program-book` 브랜치에서 검증·구현된 **`Cartea v0.3.0` 뉴런-시냅스 엔진**, **신규 5종 스킬(`/social-book`, `/social-book-cartea`, `/program-book`, `/program-book-cartea`, `/korean-tech-prose`)**, 그리고 **한국어 맞춤법 및 컴퓨터 외래어 원형 보존 원칙**을 메인(`main`) 브랜치와 기존 스킬 생태계에 통합할 때 메인 스킬 담당자가 바로 참조할 수 있도록 정리한 인수인계 문서입니다.

## 1. 핵심 변경 요약 (메인 브랜치 병합 체크포인트)

1. **`Cartea v0.3.0` 엔진 업그레이드 (`cartea/engine_rust/`)**:
   - `cartea.anchor.json`(`cartea-anchor-v3`)에 `partition_kind`, `synapse_mode`, `contamination_vectors`, `interface_contracts`(`provides`, `consumes`), `book_links_rel` 필드가 추가되었으며, `cartea compile` 재실행 시에도 해당 필드가 지워지지 않고 그대로 보존됩니다.
   - 깨진 앵커 파일이나 알 수 없는 모드는 비격리 기본값으로 열리지 않고 즉시 `bbb_sealed`(실패 시 봉인, Fail-Closed)로 차단됩니다.
   - `cartea.atlas.json`(`cartea-multi-atlas-v3`)에 `sealed_count`와 `synapse_graph`(`edges`, `cycles`, `diagnostics`)가 추가되었고, CLI `cartea synapse-trace <contract_id|map_id>` 및 MCP 도구 `cartea_synapse_trace`가 추가되었습니다.
2. **스킬 명령어의 상대경로 옵션 표기 정정 (`--allow-root`)**:
   - `Cartea` 샌드박스는 보안상 `--dir ..` 형태의 상위 경로 이탈을 차단하므로, 상위 폴더를 스캔해야 하는 모든 기존 스킬 문서(`/youtube-book`, `/youtube-book-cartea`, `/music-book-cartea` 등)의 예시 명령을 `cartea --allow-root <상위루트> atlas-list --dir .` 형태로 순차 통일해 주십시오.
3. **신규 5종 스킬 추가 (`skills/`, 총 32종 -> 37종)**:
   - `skills/social-book/SKILL.md`: 커뮤니티·SNS 여론 실측 탐구 및 데이터 연동 3부작 인터랙티브 교재 빌더
   - `skills/social-book-cartea/SKILL.md`: 미반영 커뮤니티·벤치마킹 자료의 `q-02` 관찰 시냅스(`OBSERVATION`) 일괄 지도화 배치 스킬
   - `skills/program-book/SKILL.md`: 확정된 척추(`s-*`)·독립 모듈(`m-*`) 설계 기반 데이터 연동 아키텍처 교재 빌더
   - `skills/program-book-cartea/SKILL.md`: 프로그램 개발 문서의 오염 방화벽(`q-*`) 및 뉴런-시냅스 모듈(`s-*`, `m-*`) 일괄 분리·지도화 배치 스킬
   - `skills/korean-tech-prose/SKILL.md`: 한국어 맞춤법 교정 및 컴퓨터 파생 외래어 억지 직역(`버전→판`, `이미지→그림` 등) 방지·복원 최종 검수 스킬

## 2. 기존 `-book` 계열 스킬(`/youtube-book`, `/music-book`)에 공통 반영할 2대 원칙

메인 스킬 담당자께서는 기존 `/youtube-book`과 `/music-book`(`7단계 /music-7th-ebook`)을 유지보수하실 때도 이번 브랜치에서 확립된 아래 두 가지 원칙을 공통 마감 게이트로 연결해 주십시오.

1. **교재(`HTML/MD`)와 `Cartea` 정량 데이터의 양방향 링크(`book_links.json`) 의무화**:
   - 교재 각 장·절에는 연결된 `Cartea` 노드 고유 식별자(`data-cartea-node="<map_id>:<node_id>"`)와 노드 해시(`data-cartea-sha="<sha256>"`, 마크다운은 `<!-- cartea-node: ... -->`)를 삽입합니다.
   - `book_links.json`을 단일 진실 공급원(Single Source of Truth)으로 두어 수치는 `Cartea` 지도·정량 데이터셋이 원본을 맡고, 맥락 설명은 교재가 원본을 맡도록 연결합니다. 링크가 끊어졌거나 데이터 해시가 달라진 장은 출고 전 재검토 경고를 띄웁니다.
2. **최종 출고 직전 `/korean-tech-prose` 검수 단계 연결**:
   - 실행 순서: `초안 집필 -> /humanizer (AI 상투구 제거) -> /korean-tech-prose (한국어 맞춤법 + 컴퓨터 외래어 원형 보존 검수) -> 링크·해시 및 보안 스캔(pioneer-sec-audit) -> 출고`.
   - 컴퓨터에서 파생되어 한국어에 정착한 외래어(`버전`, `이미지`, `엔진`, `프레임워크`, `렌더링`, `프레임`, `스레드`, `텍스처`, `셰이더`, `인터페이스`, `모드`, `세이브`, `로드`, `버퍼`, `캐시`, `빌드`, `컴파일`, `브랜치`, `커밋`, `푸시`, `데이터베이스`, `스키마`, `인덱스`, `노드`, `시냅스`, `토큰`, `프롬프트`)를 `판`, `그림`, `갈래`, `짓기`, `허용 뿌리`, `낱장 지문`처럼 어색하게 직역하지 않고 그대로 사용합니다. (단, `컨텐츠 -> 콘텐츠`, `메세지 -> 메시지`, `어플리케이션 -> 애플리케이션` 같은 외래어 맞춤법 오타 교정과 코드 바깥의 받침 조사 `을/를`, `이/가` 교정은 적극 수행합니다.)

## 3. 설치 스크립트(`install.ps1` / `install.sh`) 및 문서 동기화 안내

- `install.ps1`과 `install.sh`는 `skills/` 하위 폴더를 자동으로 순회하여 복사하므로 별도 하드코딩 수정 없이 신규 5종 스킬이 즉시 설치되며, `cargo install --path cartea/engine_rust --force` 실행 시 `Cartea v0.3.0`이 전역 설치됩니다.
- 다국어 README(`README.md`, `README.ko.md`, `README.ja.md`, `README.de.md`) 중 한국어와 영어 README에는 개편된 `cartea/` 뉴런-시냅스 폴더 구조와 37종 스킬 트리가 반영되어 있으니, 일본어·독일어 README 번역 갱신 시 동일 트리 구조를 반영해 주십시오.
