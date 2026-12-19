# `gamebook-graphify` 자체 내장 데이터 + 외부 상대경로 소스 분리 지원 안내서 (`V.0.0.03`)

이 폴더는 **1) 엔진·지도 폴더 자체의 이름이 바뀌거나(`..\catagorism`)**, **2) 지도를 구성하는 원본 자료 소스 폴더가 전혀 다른 위치에 따로 놓이더라도** 두 쪽 모두 **100% 상대경로**로 연결되며, 외부 폴더 없이 이 폴더 하나만 떼어 가도 자체 내장 데이터(`./_builtin_sources/`)로 열람과 재컴파일이 모두 가능하도록 설계되어 있습니다.

---

## 1. 데이터 저장 위치와 4단계 상대경로 탐색 우선순위

참고했던 초기 외부 엑셀 파일(`99_개발 참고사례` 등)은 이미 스키마 JSON으로 정제되어 더 이상 참조하지 않습니다. `gamebook-graphify`는 실행 시 아래 순서대로 **상대경로**만 탐색해 데이터를 읽습니다.

1. **명시적 외부 소스 상대경로 (`--source` / `?source=` / MCP `source_rel`)**:
   - 엔진 폴더와 자료 소스 폴더를 서로 다른 곳에 따로 두었을 때 지정한 상대경로(예: `--source "..\..\my_game_data"`)를 최우선으로 읽습니다.
2. **`graphify.anchor.json`에 등록된 `source_dirs_rel` 상대경로 목록**:
   - `gamebook-graphify set-source --dir "..\catagorism" --source "..\..\my_game_data"` 명령을 한 번 실행해 두면, `catagorism/graphify.anchor.json` 안에 순수 상대경로가 저장되어 이후 `--source`를 생략해도 분리된 외부 자료 폴더를 자동으로 찾아갑니다.
3. **인접 형제 폴더 자동 탐색 (`..`)**:
   - 같은 상위 프로젝트 안에 데이터셋 폴더가 있으면 폴더 이름이 무엇이든 내부 시그니처(`commercial_tables`, `slots`)로 자동 인식합니다.
4. **폴더 내부 자체 내장 원본 (`./_builtin_sources/`)**:
   - `compile`할 때마다 최신 원본 스키마와 슬롯 JSON이 이 폴더 안의 `./_builtin_sources/schema.builtin.json` 및 `slots.builtin.json`에 자동 동기화됩니다.
   - 따라서 **외부 자료 폴더 없이 이 폴더(`catagorism`) 하나만 다른 프로젝트나 GitHub에 통째로 옮겨도**, 이미 만들어진 지도(`index.latest.html`, `graph.latest.json`) 열람은 물론 `./_builtin_sources/` JSON을 수정해 지도를 새로 `compile`하는 것까지 독립적으로 작동합니다.

---

## 2. 상황별 사용 예시 (GUI 스튜디오 + CLI + API 모두 상대경로)

### 상황 0. 원클릭 GUI 스튜디오 창으로 지도 자동 스캔 · 구축 (`0% -> 100% -> 구축 완료`)
외부 폴더에 강의 폴더(`[#002]`, `[#003]`...)나 `.csv`/`.md` 파일이 쌓였을 때, 폴더 안의 **`00_지도구축_스튜디오_실행.cmd`**를 더블클릭(또는 `gamebook-graphify gui`)하면 전용 스튜디오 창이 열립니다.
- 우상단 **`[지도 구축 실행 (자동 스캔 · 저장)]`** 버튼을 누르면 5단계 실시간 진행률(`18% -> 38% -> 62% -> 86% -> 100%`)과 함께 **`구축 완료 · 100%`** 배지가 켜지고, 기존 지도는 `./.Old/graph.prev.json`에 백업된 뒤 `./graph.latest.json`, `./_builtin_sources/ingested_uploads.json`, `./index.latest.html`에 즉시 저장·반영됩니다.

### 상황 A. 이 폴더만 `catagorism`으로 이름을 바꿔 다른 프로젝트에 단독으로 넣었을 때
외부 소스 지정 없이 그대로 동작합니다(`./_builtin_sources/` 내장 원본 자동 사용).
```powershell
gamebook-graphify discover --dir "..\catagorism"
gamebook-graphify compile --dir "..\catagorism"
gamebook-graphify query-node ITEM_DATA --dir "..\catagorism"
```

### 상황 B. 엔진은 `..\tools\catagorism`에 두고, 자료 소스는 `..\..\기획자료_폴더`에 따로 두었을 때
```powershell
# 방법 1: 실행할 때 상대경로 2개(--dir, --source) 전달
gamebook-graphify compile --dir "..\tools\catagorism" --source "..\..\기획자료_폴더"

# 방법 2: 연결 상대경로를 graphify.anchor.json에 영구 등록 후 편하게 호출
gamebook-graphify set-source --dir "..\tools\catagorism" --source "..\..\기획자료_폴더"
gamebook-graphify compile --dir "..\tools\catagorism"
```

### 상황 C. HTTP API 또는 무경로 MCP에서 분리된 두 상대경로 조회
- **HTTP API**: `GET http://127.0.0.1:7878/api/v1/node/ITEM_DATA?dir=../tools/catagorism&source=../../기획자료_폴더`
- **MCP 도구 인자**: `{"node_id": "ITEM_DATA", "relative_dir": "..\\tools\\catagorism", "source_rel": "..\\..\\기획자료_폴더"}`
