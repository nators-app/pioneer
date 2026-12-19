#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
웹사이트 REA 역설계 표준 폴더 및 버전 스캐폴딩 스크립트
- 루트: C:\\REA Website\\<NN>_<사이트명>
- 작가 보고용 시안: _작가 보고용 시안\\V.<버전>\\<YYMMDD>_<HH>h_<버전>_<소제목>\\
- 번호연번 폴더(01~05): 동일 버전 규칙(V.0.0.00 -> V.0.1.00 -> V.0.1.01 ... -> V.1.0.00) 적용
- 기존 파일 덮어쓰기/삭제 절대 금지
"""

import argparse
import json
from datetime import datetime
from pathlib import Path


NUMBERED_FOLDERS = [
    "01_전페이지_원본조사_데이터",
    "02_시스템_REA_역설계서",
    "03_역공학_홈페이지_구현본",
    "04_회차별_100대_개선체크리스트",
    "05_우리홈페이지_적용구분_매트릭스",
]


def normalize_version(ver: str) -> str:
    v = ver.strip()
    if v.upper().startswith("V."):
        v = v[2:]
    elif v.upper().startswith("V"):
        v = v[1:]
    parts = v.split(".")
    if len(parts) != 3:
        raise ValueError(f"버전은 '0.0.00' 형식이어야 합니다: {ver}")
    major, minor, patch = int(parts[0]), int(parts[1]), int(parts[2])
    return f"{major}.{minor}.{patch:02d}"


def scaffold_project(
    base_dir: Path,
    site_no: str,
    site_name: str,
    version: str,
    subtitle: str,
    timestamp_tag: str | None = None,
    include_baseline: bool = True,
) -> dict:
    norm_ver = normalize_version(version)
    ver_folder = f"V.{norm_ver}"
    now = datetime.now()
    ts = timestamp_tag or f"{now.strftime('%y%m%d')}_{now.strftime('%H')}h"

    project_root = base_dir / f"{site_no}_{site_name}"
    project_root.mkdir(parents=True, exist_ok=True)

    created_paths = []

    # 1) _작가 보고용 시안
    preview_dir = (
        project_root
        / "_작가 보고용 시안"
        / ver_folder
        / f"{ts}_{norm_ver}_{subtitle}"
    )
    preview_dir.mkdir(parents=True, exist_ok=True)
    created_paths.append(str(preview_dir))

    # 2) 번호연번 폴더 (01 ~ 05)
    for folder_name in NUMBERED_FOLDERS:
        if include_baseline and norm_ver != "0.0.00":
            # 04번(100대 체크리스트)은 0.1.00부터 시작, 01~03,05는 0.0.00 베이스라인 보유
            if not folder_name.startswith("04_"):
                base_v_dir = project_root / folder_name / "V.0.0.00"
                base_v_dir.mkdir(parents=True, exist_ok=True)
                created_paths.append(str(base_v_dir))
        target_v_dir = project_root / folder_name / ver_folder
        target_v_dir.mkdir(parents=True, exist_ok=True)
        created_paths.append(str(target_v_dir))

    # 3) 버전 이력 장부 (덮어쓰기 대신 새 버전 기록 추가)
    ledger_dir = project_root / "00_프로젝트_버전장부"
    ledger_dir.mkdir(parents=True, exist_ok=True)
    ledger_file = ledger_dir / f"버전기록_V.{norm_ver}_{ts}.json"
    if not ledger_file.exists():
        payload = {
            "site_code": f"{site_no}_{site_name}",
            "version": norm_ver,
            "version_folder": ver_folder,
            "created_at": now.isoformat(timespec="seconds"),
            "timestamp_tag": ts,
            "subtitle": subtitle,
            "preview_directory": str(preview_dir.relative_to(project_root)),
            "numbered_directories": [f"{f}\\{ver_folder}" for f in NUMBERED_FOLDERS],
        }
        ledger_file.write_text(
            json.dumps(payload, ensure_ascii=False, indent=2), encoding="utf-8"
        )

    return {
        "project_root": str(project_root),
        "version": norm_ver,
        "version_folder": ver_folder,
        "preview_dir": str(preview_dir),
        "created_count": len(created_paths),
    }


def main():
    parser = argparse.ArgumentParser(description="웹사이트 REA 폴더·버전 생성기")
    parser.add_argument("--base-dir", default=r"<REA_WEBSITE_WORKSPACE>", help="REA 루트 경로")
    parser.add_argument("--site-no", required=True, help="2자리 연번 (예: 01)")
    parser.add_argument("--site-name", required=True, help="대상 사이트명 (예: Sample_Recipe_Portal)")
    parser.add_argument("--version", required=True, help="버전 (예: 0.1.00, 0.1.01, 1.0.00)")
    parser.add_argument("--subtitle", required=True, help="시안 폴더 소제목")
    parser.add_argument("--ts", default=None, help="YYMMDD_HHh 강제 지정 (생략 시 현재 시각)")
    parser.add_argument(
        "--no-baseline", action="store_true", help="V.0.0.00 베이스라인 폴더 자동생성 생략"
    )
    args = parser.parse_args()

    result = scaffold_project(
        base_dir=Path(args.base_dir),
        site_no=args.site_no,
        site_name=args.site_name,
        version=args.version,
        subtitle=args.subtitle,
        timestamp_tag=args.ts,
        include_baseline=not args.no_baseline,
    )
    print(json.dumps(result, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
