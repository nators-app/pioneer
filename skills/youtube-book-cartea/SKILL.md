---
name: youtube-book-cartea
description: 그동안 지도에 반영되지 않은 /youtube-book 강의·동향 분석·장부·유튜브/GEO 리서치 폴더를 스캔해 N개 물리 격리 Cartea 지도 중 지정된 카트리지에 정량 데이터만 일괄 구축하는 독립 배치 스킬. /youtube-book-Cartea, /youtube-book-cartea, 미반영 분석자료 일괄 지도화를 말하면 활성화한다.
---

# `/youtube-book-Cartea` (`/youtube-book-cartea`): 미반영 분석자료 일괄 수집 & N개 독립 `Cartea` 지도 배치 빌더

개별 영상을 한 편씩 교재(`HTML` + `4문서`)로 집필하는 `/youtube-book`과 달리, **이미 쌓여 있는 미반영 분석 폴더들(과거 강의, 동향 리포트, 스팀 장부, 유튜브 홍보 맥락, 알고리즘 분석, GEO 마케팅 자료 등)을 한꺼번에 스캔하여 해당 도메인 전용 `Cartea` 독립 지도에 정량 노드로 일괄 편입(`0% -> 100%`)**하는 독립 실행 배치 스킬이다.

> [!IMPORTANT]
> `Cartea`는 Graphify(MIT)에서 구조만 착안해 순정 Rust(`stdlib`)로 새로 쓴 독립 구현 엔진(Graphify 코드 미포함)입니다. 기존 파이썬 `graphify`로 교체하거나 삭제하면 배치 컴파일러(`cartea init-map`, `cartea compile`, `cartea atlas-sync`)와 `_Cartea_run.bat`이 작동하지 않습니다.

---

## 1. 착수 게이트: 도메인 물리 격리 확인 (`/grill-me` 쉬운 말 확인)

배치 수집을 시작하기 전에 상위 폴더의 `cartea.atlas.json`을 먼저 조회(`cartea atlas-list --allow-root <상위루트> --dir .`)하고, 아래 원칙으로 **어느 지도 서랍(카트리지)에 넣을지** 확인한다.

1. **서로 다른 성격의 자료는 절대 한 지도에 섞지 않는다 (`strict_physical_isolation`)**:
   - 실제 게임 코딩·DB 설계용 강의(`_04_강의연재`) -> `map-01-game-blueprint` (`role: blueprint`)
   - 재미있는 게임을 가르는 심사 기준·스팀 장부·동향 -> `map-02-fun-judge-lab` (`role: judge_lab`)
   - 재미있는 게임을 추천하는 유튜버의 홍보 맥락 분석 -> `map-03-yt-pitch-context` (`role: yt_pitch_context`)
   - AI·게임 강의 유튜브 알고리즘 탐색 분석 -> `map-04-yt-algo-discovery` (`role: yt_algo_discovery`)
   - GEO 매칭 기반 글로벌 게임 홍보 전략 -> `map-05-geo-marketing` (`role: geo_marketing`)
   - 그 외 신규 주제 -> `map-N-<주제>` 신규 격리 지도로 분기!
2. **새 주제 자료가 들어왔는데 맞는 지도가 아직 없으면**:
   - 기존 1번 본지도에 억지로 구겨 넣지 않고, `/grill-me`로 중학생도 이해하기 쉬운 이유를 설명한 뒤 `cartea init-map`으로 새 독립 지도 폴더와 `_Cartea_run.bat`을 깨끗하게 생성한다.

---

## 2. 4단계 독립 배치 실행 절차

1. **해시 장부 대조로 미반영·변경분만 선별 (`Idempotent Delta Scan`)**:
   - 대상 지도 폴더의 `./_builtin_sources/ingested_uploads.json`에 기록된 `content_hash`와 디스크의 `[#NNN]` 폴더, `.csv`, `.jsonl`, `rubric_*.json`을 대조한다.
   - 이미 동일한 해시로 반영된 자료는 자동 `[SKIP]`하고, 새로 추가되었거나 수정된 자료만 추출한다.
2. **산문 배제 & 신호등 등급(`authority_tier`) 자동 부여**:
   - 인간 열람용 긴 산문이나 HTML 본교재를 통째로 복사하지 않고, 연결 슬롯(`S01~S25`), 테이블 키, 레코드 건수, 핵심 정량 조건만 정제해 컨텍스트 오염을 막는다.
   - 강의·유튜브 관찰 자료는 `OBSERVATION`, 실험 중인 심사표·장부는 `EXPERIMENTAL` 등급을 부여한다.
3. **순정 Rust `Cartea` 일괄 컴파일 & 책꽂이 목차 동기화**:
   - `cartea compile --allow-root <상위루트> --dir ./<대상_지도_폴더>`를 실행해 `graph.latest.json`, `CARTEA_REPORT.latest.md`, `index.latest.html`, `_Cartea_run.bat`을 갱신한다.
   - 이어서 `cartea atlas-sync --allow-root <상위루트> --dir .`를 실행해 `cartea.atlas.json` 전체 지도 목차와 시냅스 연결 통계를 최신화한다.
4. **무단 묵살 금지(`No Silent Veto`) 충돌 리포트 & 버전 승격 점검**:
   - 새로 편입된 `OBSERVATION` / `EXPERIMENTAL` 자료가 기존 규칙과 충돌하는 지점이 있으면 **절대 에이전트가 임의로 빼지 않고**, 중학생도 이해할 쉬운 말로 `(1) 채택·변형 추천 이유`와 `(2) 제외 추천 이유`를 나란히 적어 작가님께 `/grill-me`로 보고한다.
   - `blueprint` 본지도의 경우 `V.0.1.00`(`_장편성`) 또는 `V.1.0.00`(`_단행본`) 승격 조건 충족 여부를 함께 브리핑한다.
