#!/usr/bin/env python3
"""
compose_editable_4cut_svg.py
Builds 1920x1080 (16:9) text-editable SVG 4-panel Nano Banana comics (plus 1920x1080 PNG render mirror).

Each output .svg embeds the 1920x1080 text-free 2x2 artwork as a self-contained data URI
and places clean, human-editable <g id="panel-N-editable-text"><text>...</text></g> overlays
for all 4 panels so every Korean/English label can be edited directly in any text or vector editor.
"""

import argparse
import base64
import html
import io
import json
import pathlib
from PIL import Image, ImageDraw, ImageFont


DEFAULT_PANEL_BOXES = [
    (64, 42, 856, 114),
    (994, 42, 856, 114),
    (64, 562, 856, 114),
    (994, 562, 856, 114),
]

ACCENT_COLORS = ["#1E7A56", "#0D7A8A", "#B85D3B", "#1E7A56"]
ACCENT_RGBS = [
    (30, 122, 86, 255),
    (13, 122, 138, 255),
    (184, 93, 59, 255),
    (30, 122, 86, 255),
]


def fit_1920x1080_jpeg_bytes(img_path: pathlib.Path, quality: int = 90) -> tuple[Image.Image, bytes]:
    im = Image.open(img_path).convert("RGB")
    target_w, target_h = 1920, 1080
    src_ratio = im.width / im.height
    dst_ratio = target_w / target_h
    if abs(src_ratio - dst_ratio) > 0.02:
        if src_ratio > dst_ratio:
            new_w = int(im.height * dst_ratio)
            left = (im.width - new_w) // 2
            im = im.crop((left, 0, left + new_w, im.height))
        else:
            new_h = int(im.width / dst_ratio)
            top = (im.height - new_h) // 2
            im = im.crop((0, top, im.width, top + new_h))
    im_resized = im.resize((target_w, target_h), Image.Resampling.LANCZOS)
    buf = io.BytesIO()
    im_resized.save(buf, format="JPEG", quality=quality, optimize=True)
    return im_resized, buf.getvalue()


def resolve_panel_box(idx: int, pdata: dict) -> tuple[int, int, int, int]:
    dx, dy, dw, dh = DEFAULT_PANEL_BOXES[idx]
    bx = int(pdata.get("x", dx))
    by = int(pdata.get("y", dy))
    bw = int(pdata.get("w", dw))
    line2 = str(pdata.get("line2", "")).strip()
    default_h = 144 if line2 else dh
    bh = int(pdata.get("h", default_h))
    return bx, by, bw, bh


def build_svg_string(jpeg_bytes: bytes, chapter_badge: str, panels: list[dict]) -> str:
    b64 = base64.b64encode(jpeg_bytes).decode("ascii")
    parts = [
        '<?xml version="1.0" encoding="UTF-8"?>',
        '<svg xmlns="http://www.w3.org/2000/svg" width="1920" height="1080" viewBox="0 0 1920 1080" role="img" aria-label="'
        + html.escape(chapter_badge)
        + '">',
        "  <defs>",
        '    <style type="text/css"><![CDATA[',
        "      .card-bg { fill: #FDFBF7; fill-opacity: 0.94; stroke: #1F1B16; stroke-width: 2.2; }",
        "      .panel-badge-text { font-family: 'Pretendard', 'Noto Sans KR', 'Malgun Gothic', 'Apple SD Gothic Neo', sans-serif; font-size: 19px; font-weight: 600; fill: #FFFFFF; }",
        "      .panel-title { font-family: 'Pretendard', 'Noto Sans KR', 'Malgun Gothic', 'Apple SD Gothic Neo', sans-serif; font-size: 23px; font-weight: 600; fill: #1F1B16; }",
        "      .panel-line { font-family: 'Pretendard', 'Noto Sans KR', 'Malgun Gothic', 'Apple SD Gothic Neo', sans-serif; font-size: 20px; font-weight: 500; fill: #332E29; }",
        "    ]]></style>",
        '    <filter id="softShadow" x="-4%" y="-6%" width="108%" height="116%">',
        '      <feDropShadow dx="0" dy="3" stdDeviation="4" flood-color="#1F1B16" flood-opacity="0.14"/>',
        "    </filter>",
        "  </defs>",
        f'  <image id="nanobanana-4panel-art" x="0" y="0" width="1920" height="1080" preserveAspectRatio="xMidYMid slice" href="data:image/jpeg;base64,{b64}"/>',
    ]

    for idx in range(4):
        pdata = panels[idx] if idx < len(panels) else {}
        bx, by, bw, bh = resolve_panel_box(idx, pdata)
        cardless = bool(pdata.get("cardless", False))
        badge = html.escape(str(pdata.get("badge", f"{idx + 1}컷")))
        title = html.escape(str(pdata.get("title", "")))
        line1 = html.escape(str(pdata.get("line1", "")))
        line2 = html.escape(str(pdata.get("line2", "")))
        accent = ACCENT_COLORS[idx % len(ACCENT_COLORS)]

        parts.append(f'  <g id="panel-{idx + 1}-editable-text" data-panel="{idx + 1}">')
        if not cardless:
            parts.append(
                f'    <rect class="card-bg" x="{bx}" y="{by}" width="{bw}" height="{bh}" rx="14" filter="url(#softShadow)"/>'
            )
        parts.extend(
            [
                f'    <rect x="{bx + 14}" y="{by + 14}" width="72" height="34" rx="9" fill="{accent}"/>',
                f'    <text class="panel-badge-text" x="{bx + 50}" y="{by + 38}" text-anchor="middle">{badge}</text>',
                f'    <text class="panel-title" x="{bx + 100}" y="{by + 39}">{title}</text>',
                f'    <text class="panel-line" x="{bx + 18}" y="{by + 84}">{line1}</text>',
            ]
        )
        if line2.strip():
            parts.append(f'    <text class="panel-line" x="{bx + 18}" y="{by + 118}">{line2}</text>')
        parts.append("  </g>")

    parts.append("</svg>\n")
    return "\n".join(parts)


def load_korean_font(size: int, bold: bool = False) -> ImageFont.FreeTypeFont | ImageFont.ImageFont:
    candidates = (
        ["C:/Windows/Fonts/malgunbd.ttf", "C:/Windows/Fonts/malgun.ttf"]
        if bold
        else ["C:/Windows/Fonts/malgun.ttf", "C:/Windows/Fonts/malgunbd.ttf"]
    )
    for fp in candidates:
        p = pathlib.Path(fp)
        if p.exists():
            return ImageFont.truetype(str(p), size=size)
    return ImageFont.load_default()


def render_png_mirror(base_im: Image.Image, panels: list[dict], png_out: pathlib.Path) -> None:
    canvas = base_im.convert("RGBA")
    overlay = Image.new("RGBA", (1920, 1080), (0, 0, 0, 0))
    draw = ImageDraw.Draw(overlay)

    f_badge = load_korean_font(19, bold=True)
    f_title = load_korean_font(22, bold=True)
    f_line = load_korean_font(19, bold=False)

    for idx in range(4):
        pdata = panels[idx] if idx < len(panels) else {}
        bx, by, bw, bh = resolve_panel_box(idx, pdata)
        cardless = bool(pdata.get("cardless", False))
        badge = str(pdata.get("badge", f"{idx + 1}컷"))
        title = str(pdata.get("title", ""))
        line1 = str(pdata.get("line1", ""))
        line2 = str(pdata.get("line2", ""))

        if not cardless:
            draw.rounded_rectangle(
                (bx, by + 3, bx + bw, by + bh + 3),
                radius=14,
                fill=(31, 27, 22, 34),
            )
            draw.rounded_rectangle(
                (bx, by, bx + bw, by + bh),
                radius=14,
                fill=(253, 251, 247, 242),
                outline=(31, 27, 22, 232),
                width=2,
            )
        draw.rounded_rectangle(
            (bx + 14, by + 14, bx + 86, by + 48),
            radius=9,
            fill=ACCENT_RGBS[idx % len(ACCENT_RGBS)],
        )
        bbox = draw.textbbox((0, 0), badge, font=f_badge)
        tw = bbox[2] - bbox[0]
        draw.text((bx + 50 - tw / 2, by + 18), badge, font=f_badge, fill=(255, 255, 255, 255))
        draw.text((bx + 100, by + 16), title, font=f_title, fill=(31, 27, 22, 255))
        draw.text((bx + 18, by + 61), line1, font=f_line, fill=(51, 46, 41, 255))
        if line2.strip():
            draw.text((bx + 18, by + 95), line2, font=f_line, fill=(51, 46, 41, 255))

    merged = Image.alpha_composite(canvas, overlay).convert("RGB")
    merged.save(png_out, format="PNG", optimize=True)


def main() -> int:
    parser = argparse.ArgumentParser(description="Compose 1920x1080 editable SVG 4-panel Nano Banana comics.")
    parser.add_argument("--spec", required=True, help="Path to JSON spec file")
    parser.add_argument("--out-dir", required=True, help="Output directory for .svg and .png files")
    args = parser.parse_args()

    spec_path = pathlib.Path(args.spec)
    out_dir = pathlib.Path(args.out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)

    items = json.loads(spec_path.read_text(encoding="utf-8"))
    for item in items:
        cid = item["chapter_id"]
        raw_img = pathlib.Path(item["raw_image"])
        badge = item.get("chapter_title", cid)
        panels = item["panels"]

        base_im, jpeg_bytes = fit_1920x1080_jpeg_bytes(raw_img)
        svg_text = build_svg_string(jpeg_bytes, badge, panels)

        svg_out = out_dir / f"{cid}_comic_1920x1080.svg"
        png_out = out_dir / f"{cid}_comic_1920x1080.png"
        svg_out.write_text(svg_text, encoding="utf-8")
        render_png_mirror(base_im, panels, png_out)
        print(f"[OK] {svg_out.name} ({svg_out.stat().st_size // 1024} KB) + {png_out.name}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
