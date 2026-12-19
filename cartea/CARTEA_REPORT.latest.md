# CARTEA_REPORT: [map-01-game-blueprint] Game Construction Blueprint Map (`V.0.0.01`)

- **엔진**: `Cartea v0.2.0: an independent pure-Rust (stdlib only) knowledge-map engine. Its structure is inspired by Graphify (MIT); no Graphify code is included.`
- **지도 SHA-256 지문**: `44a0b3f420f57eb3f80c78d63e2b35517841ffa662c05bff4fea6b37703cb8b2` (원본 낱장 `2`건)
- **지도 역할 및 격리 정책**: `role = blueprint` · `strict_physical_isolation = false`
- **그래프 규모**: 총 노드 `113`개 / 결정론적 의존성 간선 `262`개 (슬롯 `OK 3 / 25`)

---

## 1. 핵심 허브 테이블 폭발 반경(Blast Radius) 상위 노드

| 코어 노드 ID | 계층 · 문서 | 등급 | SHA-256 앞 12자 | 하위 영향 노드 수 | 대표 연결 대상 |
| :--- | :---: | :---: | :---: | :---: | :--- |
| `TEXT_LOCALIZING` | L2 · `DB` | `LOCKED_SPEC` | `4ab59e0f2ce5` | `38`개 | `AFFECT_DATA`, `ITEM_DATA`, `NPC_DATA`, `POTION_DATA`, `SET_ITEM_DATA` |
| `MAP_DATA` | L2 · `DB` | `LOCKED_SPEC` | `bf7473668ed5` | `18`개 | `EVENT_MAP_DATA`, `EVENT_TRIGGER`, `MAP_BOSS_INFO`, `MAP_FACTOR_DATA`, `MAP_REWARD_INFO` |
| `AFFECT_DATA` | L2 · `DB` | `LOCKED_SPEC` | `dd7d0280363d` | `17`개 | `EFFECT_SIZE`, `POTION_DATA`, `SCENE_EVENT`, `SET_ITEM_DATA`, `SHOP_DATA` |
| `ICON_LIST` | L4 · `ASSET` | `LOCKED_SPEC` | `609a51805627` | `13`개 | `POPUP_SHOP_DATA`, `POTION_DATA`, `SCENARIO_DATA`, `SHOP_DATA`, `SKILL_ATTRIBUTE_DATA` |
| `ITEM_MODEL_LIST` | L4 · `ASSET` | `LOCKED_SPEC` | `23fd3a1b9c88` | `13`개 | `ITEM_DATA`, `S17`, `ITEM_LVUP_DATA`, `ITEM_MAKE_DATA`, `PVP_COLOSSEUM_DATA` |
| `DROP_DATA` | L2 · `DB` | `LOCKED_SPEC` | `6a00b29d027d` | `11`개 | `ITEM_DROP_DATA`, `NPC_DATA`, `NPC_DROP_DATA`, `S09`, `DIFFICULTY_DATA` |
| `ITEM_DATA` | L2 · `DB` | `LOCKED_SPEC` | `14fc59e7c0a3` | `11`개 | `ITEM_LVUP_DATA`, `ITEM_MAKE_DATA`, `PVP_COLOSSEUM_DATA`, `RANDOMBOX_DATA`, `REWARD_STAGE_DATA` |
| `NPC_DATA` | L2 · `DB` | `LOCKED_SPEC` | `5ba55391965d` | `8`개 | `DIFFICULTY_DATA`, `MAP_BOSS_INFO`, `MAP_FACTOR_DATA`, `NPC_FACTOR_DATA`, `SUMMON_DATA` |
| `SKILL_DATA` | L2 · `DB` | `LOCKED_SPEC` | `e48f941e0790` | `7`개 | `CHARACTER_DATA`, `LEVELUP_DATA`, `SKILL_ATTRIBUTE_DATA`, `SKILL_ENCHANT_DATA`, `S06` |
| `CHARACTER_FACTOR_DATA` | L2 · `DB` | `LOCKED_SPEC` | `dbb12084b259` | `2`개 | `S05`, `S11` |
| `MODE_OPEN_CONDITION` | L1 · `PRD` | `LOCKED_SPEC` | `2549aa250cde` | `2`개 | `S01`, `S02` |
| `NPC_MODEL_LIST` | L4 · `ASSET` | `LOCKED_SPEC` | `9fd13bac401f` | `2`개 | `S17`, `S19` |
