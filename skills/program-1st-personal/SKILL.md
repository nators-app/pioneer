---
name: program-1st-personal
description: /program-maker의 1단계 보안 기초·비밀키·이중보안·.gitignore/.env 격리·FTP 및 AWS/정적 호스팅 파일 일괄 다운로드 탈취 원천 봉쇄 전담 스킬. 첫 기능 코드를 한 줄이라도 작성하기 전에 반드시 이 스킬로 보안 바닥공사를 먼저 구축하고 적대적 탈취 점검을 통과시킨다.
---

# `/program-1st-personal`: 1단계 보안 바닥공사 · 열쇠 격리 · 호스팅 일괄탈취 원천 봉쇄

기능 코드보다 보안 경계를 먼저 세우는 1단계 스킬이다. 이 단계의 적대적 점검을 통과하기 전에는 DB나 백엔드 비즈니스 코드를 작성하지 않는다.

---

## 1. 필수 구축 6대 보안 기초

1. **열쇠 무노출 및 `.env` / OS 자격증명 격리**:
   - 소스 코드(`.rs`, `.html`, `.js`, `.toml`, `.md`)와 클라이언트 전달 파일에는 API 키, DB 암호, JWT 시크릿, 클라우드 토큰, OS 사용자 계정 경로를 단 한 글자도 적지 않는다.
   - 모든 비밀값은 런타임 환경변수(`std::env::var`) 또는 OS 보안 금고에서만 읽고, 메모리에 적재된 민감 바이트는 사용 직후 `zeroize` 개념으로 소거한다.
   - 저장소에는 값이 완전히 비워진 `.env.example`만 둔다.
2. **강제 `.gitignore` 및 공급망 방어(`deny.toml` · `.gitleaks.toml`) 선배치**:
   - 첫 `git init` 직후 `.env*`(`.env.example` 제외), `*.db`, `*.sqlite*`, `*-wal`, `*-shm`, `*.pem`, `*.key`, `_secret/`, `_Old/`, `target/`을 차단하는 `.gitignore`를 생성한다.
   - 루트에 `Cargo.toml`과 함께 `.cargo/deny.toml`(`EmbarkStudios/cargo-deny` 규격) 및 `.gitleaks.toml`을 배치한다.
3. **이중 보안 문지기(`Dual-Layer Gatekeeper`) 구조**:
   - 1차 인증(세션/토큰 검증) 뒤에 민감 리소스·파일 접근용 **2차 단기 서명 출입증(`HMAC-SHA256`, 유효시간 `60초` 이하, 1회성 Nonce 포함)** 검증 계층을 분리 설계한다.
4. **FTP / AWS S3 / 정적 웹호스팅 일괄 다운로드(Bulk Scraping) 원천 봉쇄**:
   - 평문 FTP 배포를 전면 금지한다.
   - 정적 버킷(S3 퍼블릭 버킷, Cloudflare/GitHub Pages `public/` 폴더)에는 원본 데이터셋, SQLite 파일, 순차 번호 JSON(`001.json~999.json`), 소스맵(`*.map`), `.git/` 폴더를 **절대 배치하지 않는다**(디렉터리 리스팅만 끄는 반쪽 방어 금지).
   - 모든 데이터와 보호 파일은 순정 Rust 백엔드 수문장을 통해서만 제공하며, ① IP·세션당 분당 요청 상한(Rate-Limit)과 누적 대량 조회 차단기(Bulk-Scrape Circuit Breaker), ② 서명 티켓 없는 직접 URL 호출 시 로그인 힌트조차 주지 않는 **`404 Not Found` 스텔스 응답**을 기본 탑재한다.
5. **배포 바이너리 역공학 방어 설정**:
   - `Cargo.toml`의 `[profile.release]`에 `strip = true`, `lto = true`, `panic = "abort"`를 기본 설정해 릴리즈 바이너리에 로컬 컴파일 경로와 디버그 심볼이 남지 않게 한다.
6. **자가 보안 감사 도구 연결**:
   - `pioneer-sec-audit` 스캐너를 워크스페이스에 연결해 매 단계 종료 시 자동 실행되게 한다.

---

## 2. 1단계 종료 적대적 해커 점검 (통과 전 2단계 진입 금지)

- [ ] **RT-101**: `.env`, `*.db`, `*.key` 더미 파일을 만든 뒤 `git status --porcelain`에 단 하나라도 추적 후보로 뜨는지 시험 (`0건` 필수).
- [ ] **RT-102**: 보호 리소스 URL에 서명 티켓 없이 직접 요청했을 때 `401/403`(존재 노출) 대신 `404`가 떨어지는지 시험.
- [ ] **RT-103**: 동일 IP/세션으로 초당 대량 연속 요청(일괄 크롤링 모사)을 보냈을 때 임계치에서 즉시 차단되는지 시험.
- [ ] **RT-104**: `pioneer-sec-audit` 스캔 결과 하드코딩 키·OS 계정 경로 `0건` 확인.
