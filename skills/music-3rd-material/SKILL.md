---
name: music-3rd-material
description: /music-book의 3단계 보컬 톤 고정 및 주력 악기 재료(Material)·간결한 Suno Style 카드 설계 스킬. 노래 운율과 어울리는 단일 보컬 음색과 핵심 악기 3~4개만 골라 과시형 기교(오버 멜리스마)와 유령 잔음을 차단하고, 수식어를 덜어낸 짧은 Style 문장을 확정한다. 가수 목소리 결이나 중심 반주 악기 편성을 바꾸고 싶을 때 이 단계로 되돌아온다.
---

# `/music-3rd-material`: 3단계 보컬 톤 고정 & 악기 재료 · 간결한 `Style` 카드 설계

초기 실험에서 가장 큰 함정이었던 **"여러 명곡의 화려한 수식어를 `Style` 한 칸에 다 넣었다가 노래 운율과 안 맞는 낯선 가수가 튀어나오는 현상"**과 **"AI가 실력을 뽐내듯 음을 과하게 꺾고 사람이 칠 수 없는 기타 잔음을 쏟아내는 현상"**을 설계 단계에서 차단하는 3단계 스킬이다.

---

## 1. 착수 전 `Cartea` 본지도 선행 조회 (`Cartea Read`)

- `Cartea` 본지도(`map-03-music-blueprint`)에서 1단계의 따라 부르기 쉬움 지표(`SINGABILITY_BENCHMARK`), 2단계의 구간별 출입 악기 목록(`INSTRUMENT_ENTRY_FSM`), 기존에 성공한 `Style` 간결화 규칙을 먼저 읽는다.

---

## 2. 필수 설계 4대 원칙

1. **운율과 보컬 옷 일치 (`Vocal-Prosody Fit`)**:
   - `Style` 칸은 **가수 캐스팅 시트**이고, `Lyrics [...]` 칸은 **구간별 연기 지시서**다.
   - `3·4` 일상 독백 운율의 인디 포크·발라드에는 맑고 담백한 포크·모던록 보컬 1종만 지정한다. 후반부에 폭발력을 얻겠다고 `Style`에 `smoky contralto diva`, `operatic`, `dramatic cinematic` 같은 이질적 성악·디바 수식어를 섞지 않는다(후반 열창은 4단계 `Lyrics [Final Chorus: ...]` 대괄호로 지시).
2. **주력 악기 재료 3~4개 제한 및 보컬 자리(`2~5kHz`) 비우기**:
   - 중심 반주 재료를 3~4개(예: `어쿠스틱 피아노 + 통기타/클린 기타 + 따뜻한 베이스 + 어쿠스틱 드럼 + 후반 현악 패드`)로 좁힌다.
   - AI 특유의 지저분한 유령 잔음과 선율 충돌을 막기 위해 빠른 아르페지오 남발과 복잡한 대위 선율을 배제하고, 클라이맥스 반주는 긴 화음(`whole-note pad / warm low strings`)으로 보컬 뒤를 받치게 한다.
3. **따라 부르기 쉬운 한 글자 한 음(`Syllabic`) 기조 지정**:
   - 한 글자에 여러 음을 굴리는 과시형 기교와 음 흔들림을 막고, 전반부는 곧고 담백한 음 진입(`plain straight note entries in the first half`)과 구절 끝에만 자연스럽게 남는 여운을 기본값으로 둔다.
4. **`Style` 칸 5요소 초간결 문장 공식 (수식어 과적 금지)**:
   - `Style` 칸은 아래 5요소만 `2~3줄(40~75단어 이내)`로 짧게 적는다:
     1) 장르와 정서 1단어 (예: `Korean Indie Folk-Rock Ballad, wistful steady pace`)
     2) 빠르기와 박자·조성 (`at 71 BPM in 4/4, F# Major`)
     3) 주력 악기 3~4개 (`warm acoustic piano, clean fingerstyle/arpeggio guitar, round bass, restrained acoustic drums`)
     4) 단일 보컬 톤 1구절 (`clear honest Korean indie vocal`)
     5) 앞뒤 배분 핵심 규칙 2구절 (`plain straight note entries in the first half, backing harmony and strings reserved only for the later choruses; concise human-playable arrangement`)
   - **금지어**: 곡 전체의 절정까지 죽여 버리는 전역 `stay calm` 문구는 `Style`에 넣지 않는다.

---

## 3. 단계 종료 게이트 & `Cartea` 기록 / 재진입 규칙

- **잠금 산출물**: 단일 보컬·주력 악기 재료 명세표 및 초벌 `Style of Music` 확정 문장 (`Cartea` `M04·M05` 재료 노드 기록).
- **재진입 경로**: 곡의 가수 음색 결을 바꾸거나 모던록 일렉 편성 ↔ 피아노·통기타 어쿠스틱 편성을 전환하고 싶을 때 이 스킬로 되돌아오며, 기존 4단계 확정 가사를 유지한 채 `3 → 5 → 6 → 7 → 8`을 실행한다.
