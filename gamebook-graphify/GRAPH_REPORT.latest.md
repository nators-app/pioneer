# GRAPH_REPORT: 게임 기획 종합 지식그래프 지도 (`V.0.0.01`)

- **생성 엔진**: 순정 Rust `gamebook-graphify` (Graphify MIT 스키마 호환 · 연산 모듈: 안티그래비티 카본)
- **그래프 규모**: 총 노드 `113`개 (5계층 관문 `5` · 4대 기준문서 `4` · 마스터 슬롯 `25` · 상용 실전 테이블 `79`) / 결정론적 의존성 간선 `262`개
- **현재 마스터 슬롯 충족도**: `3 / 25` (`OK` 3개 · `PENDING` 22개)
- **버전 승격 판정**: 장 편성(`V.0.1.00`) 제안 가능 = `false` / 단행본(`V.1.0.00`) 제안 가능 = `false`

---

## 1. 핵심 허브 테이블 폭발 반경(Blast Radius) 상위 노드

아래 상용 코어 테이블이 확정되지 않은 상태에서 그래픽(4계층)이나 UI부터 제작하면 연결된 하위 노드 전체가 재작업 대상이 됩니다.

| 코어 노드 ID | 계층 · 문서 | 하위 영향 노드 수(폭발 반경) | 대표 연결 대상 |
| :--- | :---: | :---: | :--- |
| `TEXT_LOCALIZING` | L2 · `DB` | `38`개 | `AFFECT_DATA`, `ITEM_DATA`, `NPC_DATA`, `POTION_DATA`, `SET_ITEM_DATA` |
| `MAP_DATA` | L2 · `DB` | `18`개 | `EVENT_MAP_DATA`, `EVENT_TRIGGER`, `MAP_BOSS_INFO`, `MAP_FACTOR_DATA`, `MAP_REWARD_INFO` |
| `AFFECT_DATA` | L2 · `DB` | `17`개 | `EFFECT_SIZE`, `POTION_DATA`, `SCENE_EVENT`, `SET_ITEM_DATA`, `SHOP_DATA` |
| `ICON_LIST` | L4 · `ASSET` | `13`개 | `POPUP_SHOP_DATA`, `POTION_DATA`, `SCENARIO_DATA`, `SHOP_DATA`, `SKILL_ATTRIBUTE_DATA` |
| `ITEM_MODEL_LIST` | L4 · `ASSET` | `13`개 | `ITEM_DATA`, `S17`, `ITEM_LVUP_DATA`, `ITEM_MAKE_DATA`, `PVP_COLOSSEUM_DATA` |
| `DROP_DATA` | L2 · `DB` | `11`개 | `ITEM_DROP_DATA`, `NPC_DATA`, `NPC_DROP_DATA`, `S09`, `DIFFICULTY_DATA` |
| `ITEM_DATA` | L2 · `DB` | `11`개 | `ITEM_LVUP_DATA`, `ITEM_MAKE_DATA`, `PVP_COLOSSEUM_DATA`, `RANDOMBOX_DATA`, `REWARD_STAGE_DATA` |
| `NPC_DATA` | L2 · `DB` | `8`개 | `DIFFICULTY_DATA`, `MAP_BOSS_INFO`, `MAP_FACTOR_DATA`, `NPC_FACTOR_DATA`, `SUMMON_DATA` |
| `SKILL_DATA` | L2 · `DB` | `7`개 | `CHARACTER_DATA`, `LEVELUP_DATA`, `SKILL_ATTRIBUTE_DATA`, `SKILL_ENCHANT_DATA`, `S06` |
| `CHARACTER_FACTOR_DATA` | L2 · `DB` | `2`개 | `S05`, `S11` |
| `MODE_OPEN_CONDITION` | L1 · `PRD` | `2`개 | `S01`, `S02` |
| `NPC_MODEL_LIST` | L4 · `ASSET` | `2`개 | `S17`, `S19` |

---

## 2. AI 에이전트 탐색 규칙

1. 새 게임을 기획하거나 기능을 추가할 때는 항상 `L1_GATE -> L2_GATE -> L3_GATE -> L4_GATE -> L5_GATE` 순서로 미결 슬롯을 조회합니다.
2. `L1_GATE`와 `L2_GATE`의 필수 슬롯(`S01~S11`)이 `PENDING`일 때 유저가 `L4_GATE`(원화·이펙트·화려한 스킨) 작업을 지시하면 즉시 기초 선행 경보를 띄우고 필요한 DB 테이블 스키마부터 확정하도록 안내합니다.
