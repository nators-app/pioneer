# StrataArk 실전 개발 및 5차 교차검증을 통해 도출한 Pioneer 프레임워크 10대 개선 보고서

본 문서는 100% 순정 Rust + Godot `4.7.2` 기반 클린룸 대형 시뮬레이션 프로젝트(`StrataArk`)를 설계·구현하고 Claude Opus 5.6과 다중 라운드 적대적 교차 감사를 수행하면서 발견한 **`Pioneer` 및 `Cartea` 프레임워크의 실전 개선 사항 10건**과 조치 내역을 정리한 기술 보고서입니다.

## 1. 즉시 반영 완료한 핵심 엔진·스캐너 개선 (P0 ~ P1)

| 번호 | 발견된 실전 문제 | 원인 및 위험도 | 이번 브랜치 조치 결과 |
| :---: | :--- | :--- | :--- |
| 1 | 오염 격리 지도가 `LOCKED_SPEC`으로 오인됨 | `Cartea v0.2.1`에서 `judge_lab`·`experimental` 외의 모든 역할이 기본 `LOCKED_SPEC`을 부여받아 격리 자료가 확정 규격으로 둔갑할 위험 | `partition_kind: contamination_quarantine` 및 비-`open` 시냅스 지도는 `OBSERVATION`/`EXPERIMENTAL`만 허용하고 `LOCKED_SPEC` 선언 시 컴파일 즉시 거부(`BBB_AUTHORITY_VIOLATION`) |
| 2 | `cartea compile` 재실행 시 확장 앵커 필드 증발 | 고정 포맷 문자열로 `cartea.anchor.json`을 덮어써 시냅스 계약이나 격리 메타데이터가 첫 컴파일에 사라짐 | `AnchorMeta`와 `write_anchor_file`(`cartea-anchor-v3`)이 `partition_kind`, `synapse_mode`, `contamination_vectors`, `interface_contracts`, `book_links_rel`을 완전 보존 |
| 3 | 깨진 앵커 파일이 비격리 `blueprint`로 열림 | JSON 파싱 실패 시 `AnchorMeta::default()`로 폴백되어 봉인이 풀리는 Fail-Open 취약점 | 앵커 파싱 실패 및 미승인 모드 값 감지 시 `anchor_corrupted = true` + `bbb_sealed`로 즉시 봉인(Fail-Closed) |
| 4 | 상위 폴더 `build-generic` 실행 시 격리 하위 폴더 흡수 | 일반 문서 스캐너가 하위 폴더의 격리 앵커를 확인하지 않고 원문을 수집함 | `generic_map.rs`가 `bbb_sealed`, `contamination_quarantine`, `strict_physical_isolation` 하위 폴더 진입을 자동 차단 |
| 5 | 세분화된 모듈 지도 간 연관 추적 수단 부재 | 지도를 10~14개로 잘게 나누면 오염은 막히지만 모듈 간 연쇄 영향 범위를 한눈에 찾기 어려움 | 인간 뇌 신경망에서 착안한 뉴런-시냅스 그래프(`synapse_graph`)와 `cartea synapse-trace` CLI/MCP 도구를 구현해 `direct`(1단계)·`possible`(2단계+) 연관을 즉시 추적 |
| 6 | 보안 스캐너(`pioneer-sec-audit`)의 동일 행 다중 경로 및 비-UTF8 사각지대 | 한 줄에 `<user>` 예시 뒤에 실제 계정 경로가 오면 첫 일치만 보고 통과시키며, `.ron`/`.godot` 확장자 미포함 및 비-UTF8 무음 손실 변환 존재 | 한 줄 내 모든 경로 패턴 반복 검사, `.ron`/`.godot`/`.gdextension`/`.tscn` 스캔 추가, 비-UTF8 파일 `SEC-UTF8-001` 및 12MB 초과 `SEC-SIZE-001` 명시 보고 반영 |
| 7 | MCP 서버의 알림(`notifications/*`) 오응답 및 `ping` 미지원 | `notifications/initialized` 외의 알림에 응답 프레임을 내보내거나 `ping`에 `-32601`을 반환함 | `cartea mcp`와 `pioneer-sec-audit mcp` 모두 `"id"`가 없는 모든 알림을 무응답 처리하고 `"ping"` 표준 응답을 지원하도록 통일 |

## 2. 템플릿 및 스킬 규약 차원에서 확립한 표준 개선 (P1 ~ P2)

| 번호 | 개선 영역 | 확립된 Pioneer 표준 설계 패턴 |
| :---: | :--- | :--- |
| 8 | SQLite `STRICT` 복합 기본키·외래키 템플릿 검증 | 다중 세이브(`save_id`) 복합 기본키 환경에서 자식 테이블 컬럼에 단독 `REFERENCES parent(id)`를 적으면 `PRAGMA foreign_keys = ON` 시 `foreign key mismatch`가 발생하므로, 반드시 테이블 하단 복합 `FOREIGN KEY (save_id, ...)`만 쓰고 실제 인메모리 SQLite 관계형 INSERT + `PRAGMA foreign_key_check`를 게이트화함 |
| 9 | 멀티코어 결정론 시뮬레이션 & MPL 경계 격리 템플릿 | 다중 거점 병렬 연산 결과를 7원소 전순서 키(`tick, site_id, phase_priority, system_id, target_entity, source_entity, emit_seq`)로 병합해 스레드 수와 무관한 해시 일치를 보장하고, Godot `gdext`(`MPL-2.0`) 같은 파일 단위 약한 카피레프트 의존성은 `.cargo/deny.toml` 전역 허용 대신 `[[licenses.exceptions]]`로 브리지 크레이트에만 한 칸 격리함 |
| 10 | 한국어 컴퓨터 외래어 억지 번역 퇴치 및 양방향 교재 링크 | `버전→판`, `이미지→그림`, `루트 폴더→허용 뿌리`, `해시→낱장 지문` 같은 부자연스러운 직역을 금지하는 `/korean-tech-prose` 검수 스킬을 신설하고, 교재(`HTML/MD`)와 `Cartea` 데이터를 `book_links.json`으로 1:1 결속함 |
