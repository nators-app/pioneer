#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
/youtube-prd-channel 마감 4중 무결성 자동 감사 스크립트
1) 보안 및 OS 사용자 계정 경로 비노출 검사
2) 시각 탈AI(Anti-Slop) 장식 이모지 제로 검사
3) 문장 탈AI(Humanizer) 금지 패턴(챗봇 잔재·산문 줄표·부정 대조문 남발) 검사
4) /checklist JSON 원장 구문 및 100문항·점수 정합성 검사
"""
import argparse
import getpass
import json
import os
import re
import sys


def run_audit(target_root: str) -> int:
    if not os.path.isdir(target_root):
        print(f"[FAIL] 대상 폴더를 찾을 수 없습니다: {target_root}")
        return 2

    current_user = getpass.getuser()
    leak_regexes = [
        (re.compile(re.escape(current_user), re.IGNORECASE), "현재 OS 계정명"),
        (re.compile(r"[A-Za-z]:\\Users\\", re.IGNORECASE), "Windows Users 절대경로"),
        (re.compile(r"[A-Za-z]:/Users/", re.IGNORECASE), "Windows Users 슬래시 절대경로"),
        (re.compile(r"OneDrive[\\/]Desktop", re.IGNORECASE), "개인 데스크톱 경로"),
        (re.compile(r"sk-ant-[A-Za-z0-9\-_]+"), "Anthropic API 키 패턴"),
        (re.compile(r"TYPESAFE_API_KEY\s*=\s*['\"][^'\"]+['\"]"), "하드코딩 API 키"),
    ]
    emoji_re = re.compile(r"[🚀✨💡🔥🎯📌✅❌⭐]")
    chatbot_re = re.compile(r"(도움이 되셨길|궁금한 점이 있으시면|자,\s*이제\s*본격적으로)")

    file_count = 0
    json_count = 0
    errors = []

    for root, _, files in os.walk(target_root):
        for fn in sorted(files):
            if not fn.lower().endswith((".md", ".json", ".csv", ".html", ".txt")):
                continue
            fpath = os.path.join(root, fn)
            rel = os.path.relpath(fpath, target_root)
            file_count += 1

            try:
                with open(fpath, "r", encoding="utf-8-sig") as f:
                    text = f.read()
            except Exception as exc:
                errors.append(f"[READ_ERR] {rel}: {exc}")
                continue

            for rgx, label in leak_regexes:
                if rgx.search(text):
                    errors.append(f"[SEC_LEAK] {rel}: {label} 검출")

            if emoji_re.search(text):
                errors.append(f"[ANTI_SLOP] {rel}: 금지 이모지 검출")

            if fn.lower().endswith(".json"):
                try:
                    data = json.loads(text)
                    json_count += 1
                    if fn.startswith("rubric_") and isinstance(data, dict):
                        max_sum = sum(c.get("max", 0) for c in data.get("criteria", []))
                        if max_sum != 100:
                            errors.append(f"[RUBRIC_MATH] {rel}: 만점 합계 {max_sum} != 100")
                except Exception as exc:
                    errors.append(f"[JSON_ERR] {rel}: {exc}")

            if fn.lower().endswith(".md"):
                for lineno, line in enumerate(text.splitlines(), 1):
                    if chatbot_re.search(line):
                        errors.append(f"[HUMANIZER_CHATBOT] {rel}:{lineno} 챗봇 잔재 표현")
                    stripped_code = re.sub(r"`[^`]*`", "", line)
                    stripped_parens = stripped_code.replace("(—)", "").replace("(–)", "")
                    if "—" in stripped_parens or "–" in stripped_parens:
                        errors.append(f"[HUMANIZER_DASH] {rel}:{lineno} 산문 내 줄표(—/–) 사용")
                    if re.search(r"단순히\s+.+아니라", line):
                        if not any(k in line for k in ("금지", "제거", "번역투", "Humanizer")):
                            errors.append(f"[HUMANIZER_CONTRAST] {rel}:{lineno} '단순히 X가 아니라 Y' 패턴")

    print(f"검사 완료 파일 수: {file_count}개 (JSON 원장: {json_count}개)")
    if errors:
        print(f"[FAIL] 총 {len(errors)}건의 위반 사항이 발견되었습니다:")
        for err in errors[:30]:
            print("  -", err)
        return 1

    print("[PASS] 보안·경로 비노출, Anti-Slop, Humanizer, JSON 원장 정합성 전 항목 0결점 통과")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description="/youtube-prd-channel 산출물 무결성 감사기")
    parser.add_argument("--root", required=True, help="감사할 _Youtube 루트 폴더 경로")
    args = parser.parse_args()
    return run_audit(args.root)


if __name__ == "__main__":
    sys.exit(main())
