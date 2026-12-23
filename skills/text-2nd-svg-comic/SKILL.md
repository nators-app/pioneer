---
name: text-2nd-svg-comic
description: /text-book 및 /text-book-cartea, /text-book-notion의 2단계 편집형 1920x1080 SVG 4컷 만화 제작 스킬. 나노바나나로 글자가 없는 16:9 4컷 배경 원화를 생성한 뒤 순수 SVG 벡터 말풍선과 <text> 한글 레이어를 결합해 언제든 글자 편집이 가능한 1920x1080 .svg 4컷 만화를 만든다.
---

# `/text-2nd-svg-comic`: 2단계 글자 편집 가능한 `1920x1080` SVG 나노바나나 4컷 만화 제작 스킬

AI 이미지 생성기가 그림 픽셀 속에 한글을 직접 구워 넣으면 글자가 깨지거나 사후 오탈자·용어 수정이 불가능해진다. 본 스킬은 **나노바나나(`image-generator`)의 무문자 4컷 일러스트**와 **표준 SVG(`viewBox="0 0 1920 1080"`) 벡터 `<text>` 레이어**를 결합하여, 화질 열화와 한글 깨짐이 `0건`이면서 메모장·VS Code·피그마·일러스트레이터 어디서든 **글자를 직접 수정할 수 있는 `1920x1080` 4컷 만화(`.svg`)**를 제작한다.

## 1. 제작 3원칙

1. **나노바나나 원화는 100% 무문자(`Zero-Baked-Text`)로 생성**:
   - `image-generator` 호출 시 `STRICTLY NO TEXT, NO LETTERS, NO NUMBERS, NO SPEECH BUBBLES` 조건을 명시하고, `16:9` 가로형 2×2 4컷 격자 안에서 **각 컷의 상단 `22 ~ 25%` 영역을 밝은 여백(벽면·하늘·배경)**으로 비워 두어 SVG 말풍선이 캐릭터 얼굴을 가리지 않게 한다.
   - 색감은 `/unslop` 웜 페이퍼 톤(`#F7F4EE` 종이 여백, `#1F1B16` 먹색 테두리, `#1E7A56` 포레스트 그린 · `#D9674C` 코랄 포인트)으로 전 장의 화풍을 통일한다.
2. **`1920x1080` 고정 규격 및 편집 가능한 `<text>` DOM 구조**:
   - 최상위 루트는 `<svg xmlns="http://www.w3.org/2000/svg" width="1920" height="1080" viewBox="0 0 1920 1080">`로 고정한다.
   - 배경 원화는 외부 경로 깨짐이 없도록 `1920x1080` 비율로 맞춘 Base64 데이터 URI(`<image id="nanobanana-art" width="1920" height="1080" href="data:image/jpeg;base64,..." />`)로 내장한다.
   - 4개 컷의 글자 레이어는 `<g id="panel-1-editable-text">` ~ `<g id="panel-4-editable-text">` 그룹으로 분리하고, 컷 제목 배지(`<text class="panel-title">`)와 핵심 대사·해설(`<text class="panel-line">`)을 경로(Path) 외곽선으로 깨뜨리지 않고 **살아 있는 `<text>` 문자열**로 보존한다.
3. **웹 · 노션 호환성 검증**:
   - 동봉된 `scripts/compose_editable_4cut_svg.py`로 `.svg` 원본과 시각 검증용 `1920x1080` `.png` 미러본을 함께 생성하고, `read_file`로 4개 컷의 말풍선 위치와 가독성을 육안 검수한다.
   - 노션 업로드 시 `.svg` 직접 업로드를 우선 시도해 인라인 렌더링(`naturalWidth > 0`)을 확인하고, 환경에 따라 래스터 미리보기가 필요할 경우 동일 좌표로 렌더링한 `1920x1080` `.png`와 편집용 `.svg` 원본 파일을 함께 제공해 열람성과 편집성을 모두 보장한다.

## 2. 표준 실행 명령

```bash
python skills/text-2nd-svg-comic/scripts/compose_editable_4cut_svg.py --spec chapter_comics_spec.json --out-dir ./assets
```
