# `gamebook-graphify` 순정 Rust 지식그래프 엔진 업그레이드 라우팅 가이드 (`/program-9th-update` · `V.0.0.02`)

본 엔진은 특정 폴더명을 하드코딩하지 않으며, 폴더 이름이 `..\_01_Graphify_종합지도`에서 `..\catagorism` 등으로 바뀌거나 다른 GitHub 저장소에 단독 커밋되어도 `graphify.anchor.json` 및 상대경로(`--dir`) 자동 탐색으로 동작합니다.

## 변경 유형별 재진입 단계 매트릭스

| 변경 유형 | 재진입 시작 단계 | 필수 재실행 테스트 및 보안 게이트 |
| :--- | :--- | :--- |
| 상대경로 탐색(`discover_relative_layout`) 또는 단독 모드(`from_compiled_graph_json`) 수정 | `Stage 1 -> 3 -> 6 -> 7` | `cargo test` (`..\catagorism` 리네임 테스트 및 절대경로/상위탈출 차단 테스트) |
| 그래프 연산 로직(폭발 반경 BFS, 승격 임계치, 선행 관문) 수정 | `Stage 3 -> 7 -> 9` | 결정론적 출력 동일성 및 `FOUNDATION_LOCK_ALERT` 회귀 검증 |
| 로컬 루프백 HTTP API(`serve-api`) 또는 무경로 `stdio` MCP 도구 확장 | `Stage 4 -> 6 -> 7` | `127.0.0.1` 바인딩 강제, `GET` 읽기 전용 제한, `pioneer-sec-audit scan` `0`건 확인 |

## 전역 설치 및 상대경로 실행 명령

```powershell
# 1. 레드팀 및 ..\catagorism 폴더명 변경 호환 테스트
cargo test

# 2. 전역 PATH 설치 (어느 프로젝트·폴더에서나 경로 지정 없이 호출 가능)
cargo install --path . --force

# 3. 형제 폴더에서 상대경로로 컴파일 및 노드 조회
gamebook-graphify compile --dir "../<폴더명>"
gamebook-graphify query-node ITEM_DATA --dir "../<폴더명>"
```
