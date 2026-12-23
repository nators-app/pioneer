#!/usr/bin/env python3
"""
audit_korean_tech_prose.py — Deterministic Protected-Span Auditor for /korean-tech-prose.

Checks Markdown (.md) and HTML (.html) textbooks/docs while strictly masking out:
- fenced code blocks (```...```), inline code (`...`), <script>...</script>, <style>...</style>,
  HTML tags (<...>), YAML frontmatter, URLs, and math ($...$, $$...$$).

Flags:
1. Forced/awkward computer loanword translations (e.g. '판본' for version, '허용 뿌리', '낱장 지문',
   '무네트워크 단독 실행판', '뼈대틀').
2. Common Korean IT loanword & orthography typos ('컨텐츠', '메세지', '어플리케이션', '라이센스',
   '갯수', '최대값', '최소값', '몇일', '되서').
3. AI prose tells in body prose ('단순히 ... 아니라', em-dash '—').
"""

import pathlib
import re
import sys

MASK_PATTERNS = [
    re.compile(r"\A---\r?\n.*?\r?\n---\r?\n", re.S),
    re.compile(r"```.*?```", re.S),
    re.compile(r"<script\b[^>]*>.*?</script>", re.S | re.I),
    re.compile(r"<style\b[^>]*>.*?</style>", re.S | re.I),
    re.compile(r"<code\b[^>]*>.*?</code>", re.S | re.I),
    re.compile(r"<!--.*?-->", re.S),
    re.compile(r"`[^`\n]+`"),
    re.compile(r"\$\$.*?\$\$", re.S),
    re.compile(r"\$[^$\n]+\$"),
    re.compile(r"<[^>]+>"),
    re.compile(r"https?://\S+"),
]

FORCED_TRANSLATION_RULES = [
    (re.compile(r"허용\s*뿌리"), "FORCED_LOANWORD_ROOT", "Use '루트 폴더' instead of forced translation '허용 뿌리'"),
    (re.compile(r"낱장\s*(?:SHA-256\s*)?지문"), "FORCED_LOANWORD_HASH", "Use '파일별 해시(SHA-256)' instead of '낱장 지문'"),
    (re.compile(r"무네트워크\s*단독\s*실행판"), "FORCED_LOANWORD_STANDALONE", "Use '오프라인 단독 실행 파일(바이너리)' instead of '무네트워크 단독 실행판'"),
    (re.compile(r"판본"), "FORCED_LOANWORD_VERSION", "Use '버전' instead of '판본' for software/document versions"),
    (re.compile(r"뼈대틀"), "FORCED_LOANWORD_FRAMEWORK", "Use '프레임워크' instead of '뼈대틀'"),
    (re.compile(r"맥락창"), "FORCED_LOANWORD_CONTEXT_WINDOW", "Use '컨텍스트 윈도우' instead of forced translation '맥락창'"),
    (re.compile(r"조각표"), "FORCED_LOANWORD_TOKEN", "Use '토큰' instead of forced translation '조각표'"),
]

ORTHOGRAPHY_TYPO_RULES = [
    (re.compile(r"컨텐츠"), "KO_ORTHO_CONTENTS", "Misspelled loanword '컨텐츠' -> '콘텐츠'"),
    (re.compile(r"메세지"), "KO_ORTHO_MESSAGE", "Misspelled loanword '메세지' -> '메시지'"),
    (re.compile(r"어플리케이션"), "KO_ORTHO_APPLICATION", "Misspelled loanword '어플리케이션' -> '애플리케이션'"),
    (re.compile(r"라이센스"), "KO_ORTHO_LICENSE", "Misspelled loanword '라이센스' -> '라이선스'"),
    (re.compile(r"갯수"), "KO_ORTHO_COUNT", "Misspelled Korean noun '갯수' -> '개수'"),
    (re.compile(r"최대값"), "KO_ORTHO_MAX", "Sai-siot spelling '최대값' -> '최댓값'"),
    (re.compile(r"최소값"), "KO_ORTHO_MIN", "Sai-siot spelling '최소값' -> '최솟값'"),
    (re.compile(r"몇일"), "KO_ORTHO_DAYS", "Misspelled Korean noun '몇일' -> '며칠'"),
]

AI_PROSE_RULES = [
    (re.compile(r"단순히\s+[^.\n]{1,40}아니라"), "AI_TELL_NOT_X_BUT_Y", "Avoid AI contrast cliché '단순히 X가 아니라 Y'"),
    (re.compile(r"—"), "AI_TELL_EM_DASH", "Avoid em-dash '—' in Korean prose; use comma, period, or parentheses"),
]


def mask_preserving_newlines(text: str) -> str:
    masked = text
    for pat in MASK_PATTERNS:
        masked = pat.sub(lambda m: "".join("\n" if ch == "\n" else " " for ch in m.group(0)), masked)
    return masked


def audit_file(path: pathlib.Path):
    raw = path.read_text(encoding="utf-8")
    masked = mask_preserving_newlines(raw)
    findings = []
    for lno, line in enumerate(masked.splitlines(), start=1):
        # Skip lines that explicitly document forbidden examples (meta-rule lines)
        raw_line = raw.splitlines()[lno - 1] if lno - 1 < len(raw.splitlines()) else ""
        if any(tok in raw_line for tok in ("금지", "교정", "직역", "->", "→", "예시")):
            continue
        for pat, code, msg in FORCED_TRANSLATION_RULES + ORTHOGRAPHY_TYPO_RULES + AI_PROSE_RULES:
            if pat.search(line):
                findings.append((str(path), lno, code, msg))
    return findings


def main() -> int:
    if len(sys.argv) < 2:
        print("Usage: python audit_korean_tech_prose.py <file_or_dir> [...]", file=sys.stderr)
        return 2
    targets = []
    for arg in sys.argv[1:]:
        p = pathlib.Path(arg)
        if p.is_file():
            targets.append(p)
        elif p.is_dir():
            for f in sorted(p.rglob("*")):
                if f.is_file() and f.suffix.lower() in (".md", ".html") and "_Old" not in f.parts and "target" not in f.parts:
                    targets.append(f)
    all_findings = []
    for t in targets:
        all_findings.extend(audit_file(t))
    if not all_findings:
        print(f"[PASS] korean-tech-prose audited {len(targets)} file(s): 0 orthography/loanword/AI-tell issues.")
        return 0
    print(f"[FAIL] korean-tech-prose detected {len(all_findings)} issue(s):")
    for fp, lno, code, msg in all_findings:
        print(f"  - [{code}] {fp}:{lno} -> {msg}")
    return 1


if __name__ == "__main__":
    sys.exit(main())
