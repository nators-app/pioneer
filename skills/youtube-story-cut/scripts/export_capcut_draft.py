#!/usr/bin/env python3
"""
export_capcut_draft.py  -  StoryboardCanvas 미연결 환경을 위한 CapCut(캣컷) 데스크톱 프로젝트 & 범용 트랙 패키지 자동 생성기
외부 의존성 없이 Python 표준 라이브러리( + ffprobe)만으로 동작하며:
1) 01_Video_60fps / 02_Voice_WAV / 03_Subtitles_SRT 번호 정렬 트랙 폴더
2) 브라우저 단독 실행형 00_프리비즈보드.html
3) CapCut Desktop 호환 draft_content.json & draft_meta_info.json (마이크로초 타임라인 정밀 매핑)
을 한 번에 생성한다.
"""
import argparse
import html
import json
import pathlib
import re
import shutil
import subprocess
import time
import uuid


def probe_duration_sec(media_path: pathlib.Path) -> float:
    out = subprocess.check_output(
        [
            "ffprobe", "-v", "error",
            "-show_entries", "format=duration",
            "-of", "default=noprint_wrappers=1:nokey=1",
            str(media_path),
        ],
        text=True,
    ).strip()
    return max(0.1, float(out))


def parse_srt(srt_path: pathlib.Path):
    if not srt_path or not srt_path.exists():
        return []
    txt = srt_path.read_text(encoding="utf-8-sig", errors="ignore")
    cues = []
    for blk in re.split(r"\n\s*\n", txt.strip()):
        lines = [ln.strip() for ln in blk.splitlines() if ln.strip()]
        if len(lines) < 3:
            continue
        m = re.match(r"(\d+):(\d+):(\d+),(\d+)\s*-->\s*(\d+):(\d+):(\d+),(\d+)", lines[1])
        if not m:
            continue
        g = [int(x) for x in m.groups()]
        s_us = int(round((g[0] * 3600 + g[1] * 60 + g[2] + g[3] / 1000.0) * 1_000_000))
        e_us = int(round((g[4] * 3600 + g[5] * 60 + g[6] + g[7] / 1000.0) * 1_000_000))
        if e_us > s_us:
            cues.append((s_us, e_us - s_us, " ".join(lines[2:])))
    return cues


def main():
    ap = argparse.ArgumentParser(description="Export CapCut Desktop draft & numbered NLE tracks")
    ap.add_argument("--cuts-dir", required=True, help="Directory containing ordered cut MP4 files")
    ap.add_argument("--audio-dir", required=True, help="Directory containing ordered cut WAV/MP3 files")
    ap.add_argument("--srt", default="", help="Optional .srt subtitle path")
    ap.add_argument("--out-dir", required=True, help="Output package directory")
    ap.add_argument("--title", default="YouTube_PRD_Project", help="Draft project title")
    args = ap.parse_args()

    cuts_dir = pathlib.Path(args.cuts_dir).resolve()
    aud_dir = pathlib.Path(args.audio_dir).resolve()
    srt_path = pathlib.Path(args.srt).resolve() if args.srt else None
    out_dir = pathlib.Path(args.out_dir).resolve()

    v_out = out_dir / "01_Video_60fps"
    a_out = out_dir / "02_Voice_WAV"
    s_out = out_dir / "03_Subtitles_SRT"
    draft_dir = out_dir / f"CapCut_Draft_{args.title}"
    for d in (v_out, a_out, s_out, draft_dir):
        d.mkdir(parents=True, exist_ok=True)

    v_files = sorted([p for p in cuts_dir.iterdir() if p.suffix.lower() in (".mp4", ".mov")])
    a_files = sorted([p for p in aud_dir.iterdir() if p.suffix.lower() in (".wav", ".mp3", ".m4a")])
    assert v_files, f"No video cuts found in {cuts_dir}"

    videos_mat, audios_mat, texts_mat = [], [], []
    v_segs, a_segs, t_segs = [], [], []
    preview_cards = []

    cur_us = 0
    for idx, vf in enumerate(v_files, start=1):
        v_dst = v_out / f"cut_{idx:02d}{vf.suffix.lower()}"
        shutil.copy2(vf, v_dst)
        vdur_s = probe_duration_sec(v_dst)
        dur_us = int(round(vdur_s * 1_000_000))

        af_dst = None
        if idx - 1 < len(a_files):
            af = a_files[idx - 1]
            af_dst = a_out / f"cut_{idx:02d}{af.suffix.lower()}"
            shutil.copy2(af, af_dst)
            adur_s = probe_duration_sec(af_dst)
            dur_us = int(round(adur_s * 1_000_000))

        vid_id = str(uuid.uuid4()).upper()
        videos_mat.append({
            "id": vid_id,
            "type": "video",
            "path": v_dst.as_posix(),
            "duration": dur_us,
            "width": 1920,
            "height": 1080,
            "material_name": v_dst.name,
        })
        v_segs.append({
            "id": str(uuid.uuid4()).upper(),
            "material_id": vid_id,
            "source_timerange": {"start": 0, "duration": dur_us},
            "target_timerange": {"start": cur_us, "duration": dur_us},
            "volume": 0.0,
        })

        if af_dst:
            aud_id = str(uuid.uuid4()).upper()
            audios_mat.append({
                "id": aud_id,
                "type": "extract_music",
                "path": af_dst.as_posix(),
                "duration": dur_us,
                "name": af_dst.name,
            })
            a_segs.append({
                "id": str(uuid.uuid4()).upper(),
                "material_id": aud_id,
                "source_timerange": {"start": 0, "duration": dur_us},
                "target_timerange": {"start": cur_us, "duration": dur_us},
                "volume": 1.0,
            })

        preview_cards.append((idx, cur_us / 1_000_000.0, dur_us / 1_000_000.0, v_dst.name, af_dst.name if af_dst else ""))
        cur_us += dur_us

    if srt_path and srt_path.exists():
        shutil.copy2(srt_path, s_out / srt_path.name)
        for s_us, d_us, cue_txt in parse_srt(srt_path):
            tid = str(uuid.uuid4()).upper()
            texts_mat.append({
                "id": tid,
                "type": "subtitle",
                "content": json.dumps({"text": cue_txt, "styles": [{"size": 7.0, "fill": {"content": {"solid": {"color": [1.0, 1.0, 1.0]}}}}]}, ensure_ascii=False),
            })
            t_segs.append({
                "id": str(uuid.uuid4()).upper(),
                "material_id": tid,
                "target_timerange": {"start": s_us, "duration": d_us},
            })

    draft_content = {
        "id": str(uuid.uuid4()).upper(),
        "duration": cur_us,
        "fps": 60.0,
        "canvas_config": {"width": 1920, "height": 1080, "ratio": "16:9"},
        "materials": {"videos": videos_mat, "audios": audios_mat, "texts": texts_mat},
        "tracks": [
            {"id": str(uuid.uuid4()).upper(), "type": "video", "segments": v_segs},
            {"id": str(uuid.uuid4()).upper(), "type": "audio", "segments": a_segs},
            {"id": str(uuid.uuid4()).upper(), "type": "text", "segments": t_segs},
        ],
    }
    draft_meta = {
        "draft_id": draft_content["id"],
        "draft_name": args.title,
        "tm_draft_create": int(time.time() * 1_000_000),
        "tm_draft_modified": int(time.time() * 1_000_000),
        "tm_duration": cur_us,
    }
    (draft_dir / "draft_content.json").write_text(json.dumps(draft_content, ensure_ascii=False, indent=2), encoding="utf-8")
    (draft_dir / "draft_meta_info.json").write_text(json.dumps(draft_meta, ensure_ascii=False, indent=2), encoding="utf-8")

    rows_html = "".join(
        f"""<div class="card">
          <div class="meta"><strong>Cut #{no:02d}</strong> · {st:.2f}s ~ {st+du:.2f}s ({du:.2f}s)</div>
          <video controls preload="metadata" src="./01_Video_60fps/{html.escape(vn)}"></video>
          {f'<audio controls preload="metadata" src="./02_Voice_WAV/{html.escape(an)}"></audio>' if an else ''}
        </div>"""
        for no, st, du, vn, an in preview_cards
    )
    board_html = f"""<!DOCTYPE html>
<html lang="ko"><head><meta charset="utf-8"><title>{html.escape(args.title)}  -  프리비즈 검수보드</title>
<style>
body{{margin:0;padding:32px;background:#F7F4EE;color:#1F1B16;font-family:'Pretendard','Malgun Gothic',sans-serif}}
h1{{margin:0 0 8px;font-size:26px}} .sub{{color:#5E554A;font-size:14px;margin-bottom:24px}}
.grid{{display:grid;grid-template-columns:repeat(auto-fill,minmax(420px,1fr));gap:18px}}
.card{{background:#FDFBF7;border:1px solid #DDD6CA;border-radius:10px;padding:14px}}
.meta{{font-size:13.5px;margin-bottom:10px}} video{{width:100%;aspect-ratio:16/9;background:#000;border-radius:6px}}
audio{{width:100%;margin-top:8px;height:34px}}
</style></head><body>
<h1>{html.escape(args.title)}  -  로컬 컷별 프리비즈 & CapCut 호환 패키지</h1>
<div class="sub">총 길이 {cur_us/1_000_000:.2f}초 · CapCut 프로젝트 폴더: <code>{html.escape(draft_dir.name)}</code></div>
<div class="grid">{rows_html}</div>
</body></html>"""
    (out_dir / "00_프리비즈보드.html").write_text(board_html, encoding="utf-8")
    print(f"CAPCUT_EXPORT_OK: {out_dir} (total {cur_us/1_000_000:.2f}s, {len(v_files)} cuts)")


if __name__ == "__main__":
    main()
