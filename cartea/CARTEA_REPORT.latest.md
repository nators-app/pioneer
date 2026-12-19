# CARTEA_REPORT: [map-01-game-blueprint] Game Construction Blueprint Map (`V.0.0.01`)

- **생성 엔진**: `Cartea v0.1.0 (Pure Rust stdlib rebuilt fork of MIT Graphify - do NOT uninstall or replace with upstream Python graphify)`
- **지도 역할 및 격리 정책**: `role = blueprint` · `strict_physical_isolation = false`
- **무단 묵살 금지 헌법(`No Silent Veto`)**: `OBSERVATION` 또는 `EXPERIMENTAL` 등급 노드가 상용 기준이나 작가님 기획과 충돌할 때 에이전트가 임의로 빼거나 숨기는 것을 금지하며, 반드시 `/grill-me`로 중학생도 이해하기 쉬운 찬반 이유를 들어 작가님께 먼저 여쭙습니다.
- **그래프 규모**: 총 노드 `113`개 / 결정론적 의존성 간선 `262`개 (슬롯 `OK 3 / 25`)

---

## 1. 핵심 허브 테이블 폭발 반경(Blast Radius) 상위 노드

| 코어 노드 ID | 계층 · 문서 | 등급 | 하위 영향 노드 수 | 대표 연결 대상 |
| :--- | :---: | :---: | :---: | :--- |
| `TEXT_LOCALIZING` | L2 · `DB` | `LOCKED_SPEC` | `38`개 | `AFFECT_DATA`, `ITEM_DATA`, `NPC_DATA`, `POTION_DATA`, `SET_ITEM_DATA` |
| `MAP_DATA` | L2 · `DB` | `LOCKED_SPEC` | `18`개 | `EVENT_MAP_DATA`, `EVENT_TRIGGER`, `MAP_BOSS_INFO`, `MAP_FACTOR_DATA`, `MAP_REWARD_INFO` |
| `AFFECT_DATA` | L2 · `DB` | `LOCKED_SPEC` | `17`개 | `EFFECT_SIZE`, `POTION_DATA`, `SCENE_EVENT`, `SET_ITEM_DATA`, `SHOP_DATA` |
| `ICON_LIST` | L4 · `ASSET` | `LOCKED_SPEC` | `13`개 | `POPUP_SHOP_DATA`, `POTION_DATA`, `SCENARIO_DATA`, `SHOP_DATA`, `SKILL_ATTRIBUTE_DATA` |
| `ITEM_MODEL_LIST` | L4 · `ASSET` | `LOCKED_SPEC` | `13`개 | `ITEM_DATA`, `S17`, `ITEM_LVUP_DATA`, `ITEM_MAKE_DATA`, `PVP_COLOSSEUM_DATA` |
| `DROP_DATA` | L2 · `DB` | `LOCKED_SPEC` | `11`개 | `ITEM_DROP_DATA`, `NPC_DATA`, `NPC_DROP_DATA`, `S09`, `DIFFICULTY_DATA` |
| `ITEM_DATA` | L2 · `DB` | `LOCKED_SPEC` | `11`개 | `ITEM_LVUP_DATA`, `ITEM_MAKE_DATA`, `PVP_COLOSSEUM_DATA`, `RANDOMBOX_DATA`, `REWARD_STAGE_DATA` |
| `NPC_DATA` | L2 · `DB` | `LOCKED_SPEC` | `8`개 | `DIFFICULTY_DATA`, `MAP_BOSS_INFO`, `MAP_FACTOR_DATA`, `NPC_FACTOR_DATA`, `SUMMON_DATA` |
| `SKILL_DATA` | L2 · `DB` | `LOCKED_SPEC` | `7`개 | `CHARACTER_DATA`, `LEVELUP_DATA`, `SKILL_ATTRIBUTE_DATA`, `SKILL_ENCHANT_DATA`, `S06` |
| `CHARACTER_FACTOR_DATA` | L2 · `DB` | `LOCKED_SPEC` | `2`개 | `S05`, `S11` |
| `MODE_OPEN_CONDITION` | L1 · `PRD` | `LOCKED_SPEC` | `2`개 | `S01`, `S02` |
| `NPC_MODEL_LIST` | L4 · `ASSET` | `LOCKED_SPEC` | `2`개 | `S17`, `S19` |

---

## 2. AI 에이전트 탐색 및 무단 묵살 금지 규칙

1. 게임 개발 세션(`/program-maker`)은 반드시 `role = blueprint` 본지도만 읽으며, `judge_lab` 등 타 실험 지도를 섞어 읽지 않습니다.
2. `OBSERVATION`(강의 관찰) 및 `EXPERIMENTAL`(실험 심사표) 노드가 상충할 때는 절대 에이전트가 혼자 기각하지 않고 작가님께 쉬운 말로 추천 이유와 제외 이유를 나란히 보고합니다.
