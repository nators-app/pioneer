#!/usr/bin/env python3
"""
verify_chapter_summary_constraints.py
Deterministically checks that every chapter in a textbook JSON spec has:
1. Exactly 4 summary bullet lines.
2. Each summary line has <= 12 words (recommended target band: 8..12 whitespace-separated eojeols).
3. Non-empty subpages[] list for clickable Notion /page (or standalone sub-section) drill-down.
"""

import json
import pathlib
import sys


def main() -> int:
    if len(sys.argv) < 2:
        print("Usage: python verify_chapter_summary_constraints.py <textbook_chapters.json>", file=sys.stderr)
        return 2

    path = pathlib.Path(sys.argv[1])
    data = json.loads(path.read_text(encoding="utf-8"))
    chapters = data.get("chapters", data if isinstance(data, list) else [])

    errors = []
    if not chapters:
        errors.append("No chapters found in spec.")

    for ch in chapters:
        cid = ch.get("chapter_id", "unknown")
        lines = ch.get("summary_4lines", [])
        if len(lines) != 4:
            errors.append(f"[{cid}] Expected exactly 4 summary lines, got {len(lines)}")
        for idx, line in enumerate(lines, start=1):
            cleaned = line.strip().lstrip("-").strip()
            words = [w for w in cleaned.split() if w]
            wcount = len(words)
            if wcount < 8 or wcount > 12:
                errors.append(
                    f"[{cid} line {idx}] Word count {wcount} out of 8..12 range: '{cleaned}'"
                )
        subpages = ch.get("subpages", [])
        if not subpages:
            errors.append(f"[{cid}] Must include at least 1 clickable subpage section ('절').")

    if errors:
        print(f"[FAIL] Chapter summary constraint check failed ({len(errors)} issue(s)):")
        for err in errors:
            print("  -", err)
        return 1

    print(f"[PASS] Verified {len(chapters)} chapter(s): all have 4 summary lines (8..12 words each) and clickable subpages.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
