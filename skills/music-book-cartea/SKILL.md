---
name: music-book-cartea
description: 그동안 지도에 반영되지 않은 /music-book 작곡 실험(Suno 초벌 테이크·포크 이력)·9종 스템 실측 로그·레퍼런스 곡 해부표·한국어 음수율 노트를 스캔해 물리 격리된 Cartea 음악 지도(map-03-music-blueprint 또는 실험 지도)에 정량 데이터만 일괄 구축하는 독립 배치 스킬. /music-book-Cartea, /music-book-cartea, 미반영 음악 분석자료 일괄 지도화를 말하면 활성화한다.
---

# `/music-book-Cartea` (`/music-book-cartea`): 미반영 음악 실험·실측 자료 일괄 수집 & 독립 `Cartea` 음악 지도 배치 빌더

노래 한 곡과 전자책 한 편을 1단계부터 8단계(`/music-8th-cartea`)까지 순차 완결하는 `/music-book`과 달리, **이미 폴더에 쌓여 있는 미반영 작곡 실험 기록들(초기 테이크 비교표, 9종 악기별 스템 음압 로그, 레퍼런스 노래 BPM·마디·코드 실측표, 한국어 음수율·준말 노트, 실패 프롬프트 기록 등)을 한꺼번에 스캔해 음악 전용 `Cartea` 독립 지도에 정량 노드로 일괄 편입(`0% -> 100%`)**하는 독립 실행 배치 스킬이다.

> [!IMPORTANT]
> `Cartea`는 [Graphify](https://github.com/Graphify-Labs/graphify)(MIT 라이선스)의 구조에서 착안해 Rust 표준 라이브러리(`stdlib`)만으로 새로 만든 독립 지식 지도 엔진이며 Graphify 코드는 들어 있지 않습니다. 파이썬 `graphify`로 덮어쓰거나 삭제하면 배치 컴파일러(`cartea init-map`, `cartea compile`, `cartea atlas-sync`)와 `_Cartea_run.bat`이 작동하지 않습니다.

## 1. 착수 게이트: 도메인 폴더 분리 확인 (`/grill-me` 쉬운 설명)

배치 수집을 시작하기 전에 상위 폴더의 `cartea.atlas.json`을 먼저 조회(`cartea atlas-list --allow-root <상위루트> --dir .`)하고, 아래 원칙으로 어느 음악 지도 폴더에 넣을지 먼저 확인한다.

1. **서로 다른 성격의 자료는 절대 한 지도에 섞지 않는다 (`strict_physical_isolation`)**:
   - 확정된 작곡·음수율·포크 리밸런싱 규칙 및 `v1.0.00` 완성곡 패키지 -> `map-03-music-blueprint` (`role: blueprint`)
   - 초벌 테이크 A/B 비교 실험, 보컬·악기 조합 테스트, 외부 레퍼런스 곡 관찰 노트 -> `map-04-music-experiment-lab` (`role: music_lab`)
   - 게임 개발 설계 지도(`map-01-game-blueprint`)나 게임 재미 심사 실험 지도(`map-02-fun-judge-lab`)와는 폴더를 완전히 분리해 컨텍스트가 섞이지 않게 지킨다.
2. **맞는 음악 지도가 아직 생성되어 있지 않으면**:
   - 기존 게임·유튜브 지도에 억지로 합치지 않고, `/grill-me`로 중학생도 이해하기 쉬운 이유를 설명한 뒤 `cartea init-map`으로 음악 전용 지도 폴더와 `_Cartea_run.bat`을 새로 생성한다.

## 2. 4단계 독립 배치 실행 절차

1. **해시(`SHA-256`) 장부 대조로 미반영·변경분만 선별 (`Idempotent Delta Scan`)**:
   - 대상 음악 지도 폴더의 `./_builtin_sources/ingested_uploads.json`에 기록된 해시값과 디스크의 곡 프로젝트 폴더, 스템 측정 `.json`/`.csv`, 프롬프트 원장 `.md`를 대조한다.
   - 이미 같은 해시로 반영된 자료는 자동 `[SKIP]`하고, 새로 추가되었거나 수정된 파일만 추려낸다.
2. **긴 산문 배제 & 권한 등급(`authority_tier`) 자동 부여**:
   - 사람이 읽는 긴 에세이나 HTML 전자책 본문을 통째로 지도에 복사하지 않고, 음악 5계층 슬롯(`M01` 박자·마디 골격, `M02` 한국어 음수율 격자, `M03` 열린 코드 루프, `M04` 악기 진입·리밸런싱 상태머신, `M05` 9종 스템 밸런스, `M06` 창작 윤리·출고 보안)에 해당하는 정량 수치와 핵심 조건만 추출한다.
   - 검증 완료된 공통 규칙은 `LOCKED_SPEC`, 개별 레퍼런스 곡 관찰치는 `OBSERVATION`, 미확정 테이크 실험은 `EXPERIMENTAL` 등급을 부여한다.
3. **Rust `Cartea` 일괄 컴파일 & 전체 지도 목차 동기화**:
   - `cartea compile --allow-root <상위루트> --dir ./<대상_음악지도_폴더>`를 실행해 `graph.latest.json`, `CARTEA_REPORT.latest.md`, `index.latest.html`, `_Cartea_run.bat`을 최신 상태로 갱신한다.
   - `cartea atlas-sync --allow-root <상위루트> --dir .`를 실행해 `cartea.atlas.json`의 전체 지도 및 시냅스 통계를 맞춘다.
4. **무단 묵살 금지(`No Silent Veto`) 충돌 보고 & 전자책 버전 승격 점검**:
   - 새로 수집한 `OBSERVATION` / `EXPERIMENTAL` 음악 노드가 기존 규칙과 부딪히면 AI가 임의로 빼지 않고, `(1) 채택·응용 추천 이유`와 `(2) 제외 추천 이유`를 쉬운 말로 나란히 적어 작가님께 `/grill-me`로 질문한다.
   - `map-03-music-blueprint`의 누적 완성곡·슬롯 충족도가 장 편성(`V.0.1.00`)이나 단행본(`V.1.0.00`) 기준을 채웠는지 함께 점검해 보고한다.
