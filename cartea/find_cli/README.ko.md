# cartea-find: Cartea 지식지도 전용 보안 강화 검색 엔진

[English](README.md) · 한국어 · [日本語](README.ja.md) · [Deutsch](README.de.md)

`cartea-find`는 Cartea가 만든 지도(`cartea.map.json`)를 읽고 키워드 다발을 넣으면 AI 호출 없이 **문서 · 소제목 · 시작~끝 줄 번호 · 이웃 문서**를 점수 순으로 돌려주는 결정론적 검색 엔진입니다. 장착 규격 **`cartea-find/adapter-1`** JSON 계약을 지원하여 로컬 오케스트레이터나 CLI 도구에 그대로 연결할 수 있습니다.

- 외부 라이브러리 `0`개인 순정 Rust 표준 라이브러리 구현 (`#![forbid(unsafe_code)]`)
- 네트워크 통신 없음 · 디스크 파일 쓰기 없음 · 외부 AI 호출 없음
- 4계층 검색 보안 방어막 (`cartea-sec/1`) 기본 내장:
  - **L0 경로 · 예약 장치명 · 봉인 폴더 차단**: 루트 밖 경로(`..`, 절대경로, 외부 심볼릭 링크), 윈도우 예약 장치명(`CON`, `NUL`, `AUX`, `COM1~9`, `LPT1~9`), 민감 파일(`.env*`, `*.pem`, `*.key`, `credentials*`), 그리고 `bbb_sealed` 봉인 닻(`cartea.anchor.json`) 하위 폴더를 닫힘 우선(Fail-Closed)으로 차단합니다.
  - **L1 & L2 색인 전 가림**: 투명 유니코드 태그·제로폭·양방향 제어 문자를 제거하고, API 키·개인키·이메일·전화번호·운영체제 사용자 계정 경로를 **색인 진입 전에 마스킹**해 줄 번호는 그대로 유지하면서 검색 오라클 공격을 원천 차단합니다.
  - **L3 간접 프롬프트 인젝션 방어**: 검색 발췌 줄 안에 숨은 도구·외부 API 강제 호출 지시문을 탐지해 경고 플래그를 달고 외부 URL을 `hxxps://`로 무해화합니다.
  - **L4 최종 출력 재검사 및 내장 카나리 자가진단 (`--sec-selftest`)**

## 사용 방법

```bash
cartea-find --root <지도폴더> "환불 규정 | 인벤토리 무게"
cartea-find --root <폴더> --open "docs/policy.md:42-67"
cartea-find --root <폴더> --json --show lines --top 12 "질문"
cartea-find --docs bundle.jsonl --map cartea.map.json --json "질문"
cartea-find --sec-selftest
```

| 옵션 | 설명 | 기본값 |
| :--- | :--- | :--- |
| `--root` | 지도를 만든 루트 폴더 | 현재 폴더 |
| `--map` | 지도 파일 경로 | `<root>/cartea.map.json` |
| `--docs` | 문서 다발 JSON Lines `{"name","title","text"}` (`-`는 표준 입력) | 없음 |
| `--split` | 검색 단위: `map`(지도 절) · `heading`(제목별) · `none`(문서 통째) | `--root`는 `map`, `--docs`는 `none` |
| `--top` | 갈래별 반환 절 개수 (`1~60`) | `5` |
| `--near` | 절마다 함께 보여 줄 이웃 절 개수 (`0~5`) | `2` (`--docs`는 `0`) |
| `--show` | `pointer`(이정표만) · `lines`(핵심 4줄) · `full`(절 전문) | `pointer` |
| `--budget` | 응답 글자 수 상한 (`500~200000`) | `20000` |
| `--guard` | 인젝션 방어 모드: `mark`(표식 및 URL 무해화) · `strict`(해당 줄 차단) | `mark` |
| `--deny` | 추가 차단 규칙 파일 (경로 및 인젝션 문구 추가 전용) | 없음 |
| `--sec-selftest` | 내장 4계층 카나리 보안 자가진단 실행 | 없음 |
| `--json` | 기계 판독용 `cartea-find/adapter-1` JSON 출력 | 꺼짐 |
| `--open` | 지도 등재 문서의 지정 줄 범위 열람 (`최대 400줄`) | 없음 |
| `--eval` | 벤치마크 질문 JSON 채점 | 없음 |

질문을 줄바꿈이나 ` | `로 나누면 한 번에 최대 5개 갈래를 동시에 검색합니다.

## 빌드 및 검증

```bash
cargo test --release
cargo build --release
./target/release/cartea-find --sec-selftest
```

## 라이선스

MIT ([LICENSE](LICENSE)). Cartea(`cartea-generic-map-v1`) 지도를 읽습니다. Cartea의 구조는 [Graphify](https://github.com/safishamsi/graphify)(MIT 라이선스)에서 착안했으며, 러스트로 새로 작성한 독립 구현으로 Graphify 코드는 들어 있지 않습니다.
