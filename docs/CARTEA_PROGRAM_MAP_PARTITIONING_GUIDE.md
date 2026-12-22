# 프로그램 개발에서의 Cartea 뉴런-시냅스(`Neuron-Synapse`) 지도 구분 및 오염 격리 설계서 (`V.0.3.00`)

- 작성 및 합의: Antigravity (설계 총괄) × Claude Opus 5.6 (`claude-opus-5-6`, 구현 리더·클린룸 교차 감사) × 작가님 (뉴런-시냅스 아키텍처 제안 및 확정)
- 적용 대상: `Cartea v0.3.0` 엔진 (`cartea/engine_rust/`) 및 `/program-maker`, `/program-book`, `/program-book-cartea`, `/social-book`, `/social-book-cartea`

## 1. 왜 프로그램 개발 지도를 하나에 몰아넣지 않고 뇌 뉴런처럼 나누는가

대형 게임이나 응용 프로그램을 AI와 함께 개발할 때 모든 기획서, 역공학 분석 메모, 커뮤니티 반응 조사, 밸런스 실험 기록, 데이터베이스 스키마를 한 폴더나 한 지도에 섞어 두면 두 가지 심각한 문제가 발생합니다.

1. 문맥 오염(`Context Contamination`): 아직 실험 중인 아이디어(`EXPERIMENTAL`)나 커뮤니티 여론 관찰(`OBSERVATION`), 혹은 저작권 방화벽 너머에 있어야 할 외부 역공학 원문이 확정된 개발 규격(`LOCKED_SPEC`)과 섞이면서 AI가 실험 메모를 확정 설계로 착각해 정상 코드를 멋대로 고치거나 저작권 경계를 침범합니다.
2. 반대로 폴더를 완전히 쪼개 놓기만 하면, 탄도 모듈을 고쳤을 때 그 결과를 받아 쓰는 인물 부상 모듈이나 화면 렌더링 브리지가 함께 수정되어야 한다는 연관 관계를 AI가 놓치게 됩니다.

이 두 문제를 동시에 해결하기 위해 `Cartea v0.3.0`은 사람의 뇌 신경망 구조를 본뜬 **뉴런-시냅스(`Neuron-Synapse`) + 뇌혈관장벽(`BBB: Blood-Brain Barrier`) 아키텍처**를 도입했습니다.

- **뉴런 세포체(`Soma` = 물리 격리된 개별 지도 폴더)**: 각 주제의 내부 문서와 세부 슬롯은 자기 폴더 안에만 작게 격리합니다. 탄도 모듈을 수정하는 AI는 탄도 지도(`13`개 노드)만 열어 보므로 토큰 낭비와 문맥 혼선이 사라집니다.
- **시냅스 포트(`Synapse Port` = `provides / consumes` 계약 단자)**: 지도끼리 내부 문서를 섞는 대신 `cartea.anchor.json`에 밖으로 내보내는 신호(`provides`)와 받아 쓰는 신호(`consumes`)만 짧게 선언합니다. `cartea atlas-sync`와 `cartea synapse-trace`가 이 단자들을 신경망처럼 이어 주어, 특정 지도를 수정할 때 `1`단계 직접 영향(`direct`)과 `2`단계 이상 연쇄 영향(`possible`)이 걸리는 다른 지도들을 즉시 찾아냅니다.
- **뇌혈관장벽(`BBB` = 오염 차단 게이트)**: 뇌혈관장벽이 혈액 속 독소가 뇌세포로 들어오는 것을 막듯, 오염 위험이 있는 카테고리는 시냅스 모드를 봉인(`bbb_sealed`)하거나 단방향 관찰(`gated_observation`)로 제한해 코어 구현 세션을 보호합니다.

## 2. 프로그램 개발 지도의 4대 구분(`partition_kind`)과 3대 시냅스 모드(`synapse_mode`)

`map_role`(`blueprint`, `social_trend_lab`, `experimental`, `bbb_sealed` 등)을 유지하면서, 프로그램 개발용 지도 성격을 명시하는 두 개의 표준 키워드 축을 `cartea.anchor.json`(`cartea-anchor-v3`)과 `cartea.atlas.json`(`cartea-multi-atlas-v3`)에 탑재했습니다.

| `partition_kind` 키워드 | 기본 `synapse_mode` | 기본 권한 등급 | 역할 및 격리·열람 규칙 |
| :--- | :---: | :---: | :--- |
| `core_spine` (공통 척추) | `open` | `LOCKED_SPEC` | 프로젝트 전체가 공유하는 헌장, 핵심 PRD, 공통 식별자(`EntityId`, `CommitKey`), 전체 `STRICT` 데이터베이스 스키마 계약. 모든 독립 모듈이 입력 시냅스로 참조 가능 |
| `sanitized_spec` (정제 명세) | `open` | `LOCKED_SPEC` | 외부 참고 자료에서 원본 코드·고유명사를 100% 제거하고 순수 수식과 상태 전이로 세탁한 기능 계약(`F-001~F-305`) 및 작가님 승인을 거쳐 승격된 기획 명세 |
| `independent_module` (독립 기능 모듈) | `open` | `LOCKED_SPEC` | 개발 마일스톤별로 열람 가능하면서도 인터페이스 계약(`provides`/`consumes`)만으로 독립 작동·검증되는 기능 단위(예: 시계·지형, 인물·이야기, 실체 탄도, 분대·용병, 다층 지하·거점, 비행선, 모드 SDK, Godot 화면 브리지, 헤드리스 MCP) |
| `contamination_quarantine` (오염 격리함) | `bbb_sealed` 또는 `gated_observation` | 봉인 또는 `OBSERVATION` / `EXPERIMENTAL` | 코어 설계와 접촉 시 저작권·권위 착각·외부 비신뢰 입력 오염이 의심되는 자료 전용 격리함. 외부로 `provides` 시냅스를 내보낼 수 없으며 `LOCKED_SPEC` 노드를 가질 수 없음 |

### 시냅스 모드(`synapse_mode`) 3단계 동작 규칙

1. `open` (양방향 계약 시냅스 허용): `provides`와 `consumes` 포트를 모두 선언할 수 있으며, 제공자에서 소비자로 흥분성 시냅스(`synapse_type: "excite"`)가 연결되어 연쇄 영향 범위를 전파합니다.
2. `gated_observation` (단방향 관찰 다이오드): 커뮤니티 동향 연구소(`q-02`)나 밸런스 실험실(`q-03`)에 적용합니다. 코어 모듈의 계약을 관찰(`consumes` -> `synapse_type: "observe"`)할 수는 있지만 밖으로 `provides` 신호를 내보낼 수 없어, 실험 메모나 커뮤니티 게시글이 실제 코드를 절대 멋대로 바꾸지 못합니다. 채택할 아이디어는 반드시 `/grill-me`로 작가님 승인을 받은 뒤 `s-01`이나 해당 `m-*` 모듈에 정제 규격으로 등록합니다(`No Silent Veto`).
3. `bbb_sealed` (뇌혈관장벽 완전 봉인): 외부 바이너리 역공학 원문이나 비영리·전염성 배제 모드 라이선스 감별 원문(`q-01`)에 적용합니다. 실제 원문 파일은 코딩 작업 루트 바깥의 별도 금고 폴더에 분리 보관하고, 엔진의 `discover`, `compile`, `query-node`, `build-generic` 접근을 모두 차단하며, 아틀라스 목차에는 경로와 제목을 숨긴 채 봉인된 지도 개수(`sealed_count`)만 투명하게 기록합니다.

## 3. 실전 적용 표준 예시 (`StrataArk` 14개 뉴런-시냅스 지도 구성)

| 구분 | 지도 ID | 핵심 담당 영역 | 주요 출력 시냅스 (`provides`) |
| :---: | :--- | :--- | :--- |
| 공통 척추 | `s-00-spine-contracts` | 클린룸 헌장, `EntityId`, 7원소 `CommitKey`, 13종 `STRICT` DB | `spine.entity_id@1`, `spine.commit_key@1`, `spine.sqlite_strict_ddl@1` |
| 정제 명세 | `s-01-cleanroom-spec` | 중립 용어로 정제된 `F-001~F-305` 수식 명세, 5세대 소재 트리 | `spec.f001_f305_contracts@1`, `spec.material_5gen_tree@1` |
| 독립 모듈 | `m-01-colony-world` | 60TPS 시계, 3차원 지형·방·온도·전력, 정수 `Path Avoid` 3D A* | `world.tick_clock_60tps@1`, `world.cell_grid_3d@1`, `world.path_avoid_astar@1` |
| 독립 모듈 | `m-02-pawn-story` | 욕구, 5겹 인간관계, 쓰러짐·출혈·응급구조, 이야기꾼 디렉터 | `pawn.life_bleed_state@1`, `pawn.social_mood@1`, `story.encounter_director@1` |
| 독립 모듈 | `m-03-ballistics` | 자사 `5×5` 실체 투사체, 엎드림 `30:70` 분배, 회피 AI, 연속 둔기 충격 | `ballistics.resolve_hit@1`, `ballistics.damage_trauma@1`, `ballistics.suppression_wave@1` |
| 독립 모듈 | `m-04-squad-mercenary` | 용병 계약, 회전 분대 진형, 비징집 기본 도주, 100인+ 접이식 그룹 바 | `squad.formation_anchor@1`, `squad.threat_policy@1`, `squad.group_bar_100plus@1` |
| 독립 모듈 | `m-05-strata-sites` | 지하 16층 유적(`z=-16..8`), 승강기 포털, 다중 거점, 지상 점거 추격조 | `strata.vertical_portal@1`, `strata.multi_site_sync@1`, `strata.surface_occupation_pursuit@1` |
| 독립 모듈 | `m-06-airship` | 타일 조립 비행선(`MobileGrid`), 강습 포드 도킹, 방폭문 산소·열 격리 | `airship.mobile_grid_vessel@1`, `airship.modular_docking@1`, `airship.bulkhead_life_support@1` |
| 독립 모듈 | `m-07-modsdk` | 3계층 모드 SDK(`RON` 패치·훅·Wasm), 최소 힙 우선순위 로더 | `modsdk.def_registry_ron@1`, `modsdk.priority_toposort@1` |
| 독립 모듈 | `m-08-godot-ui` | Godot `4.7.2` 렌더 패킷 DTO, 서버 권위 입력 검증, `MPL-2.0` 경계 | `ui.frame_render_packet@1`, `ui.authoritative_player_cmd@1` |
| 독립 모듈 | `m-09-headless-mcp` | 정직한 상태 CLI, 루트 깊이 JSON-RPC 2.0 MCP, 결정론 자동 게이트 | `mcp.jsonrpc2_stdio@1`, `mcp.determinism_gate@1` |
| 오염 격리 | `q-01-external-rea-and-banned-mods` | 외부 역공학 메타데이터 및 배제 모드 원문 (코딩 루트 밖 금고 + `bbb_sealed`) | 없음 (`sealed_count: 1` 봉인) |
| 오염 격리 | `q-02-social-community-trend-lab` | 디시 림갤 `1.6·1.7` 실측 여론 및 호평 타 게임 결합 교재 (`OBSERVATION`) | 없음 (`gated_observation` + `book_links.json`) |
| 오염 격리 | `q-03-balance-tuning-lab` | 회피 가중치(`ai_dodge_profile.ron`) 및 습격 밸런스 실험 (`EXPERIMENTAL`) | 없음 (`gated_observation`) |

## 4. 표준 CLI 및 MCP 사용법

```powershell
# 1) 독립 기능 모듈 뉴런 지도 생성
cartea init-map --allow-root . --dir cartea_synapse_atlas/m-03-ballistics --id m-03-ballistics --role blueprint --partition independent_module --synapse-mode open --consumes "spine.commit_key@1,world.cell_grid_3d@1" --provides "ballistics.resolve_hit@1"

# 2) 전체 아틀라스 및 시냅스 신경망 목차 동기화 (오류·순환·누락 계약 자동 진단)
cartea atlas-sync --allow-root . --dir cartea_synapse_atlas

# 3) 특정 지도나 계약 신호를 고칠 때 자극받는 연관 뉴런 추적 (1단계 direct / 2단계+ possible)
cartea synapse-trace m-03-ballistics --allow-root . --dir cartea_synapse_atlas
cartea synapse-trace airship.modular_docking@1 --allow-root . --dir cartea_synapse_atlas
```
