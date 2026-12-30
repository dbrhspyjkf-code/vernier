#!/usr/bin/env python3
"""Visual regression helper for Vernier.

Reads the screenshots written by scripts/ui_audit.ps1, then produces:
  * contact-sheet.jpg  - all 12 pages in one design-review sheet
  * ui-audit.md        - per-page density metrics + auto flags

The metrics are deliberately coarse (they never fail a build): they make
large empty regions and sparse pages obvious, while the contact sheet is the
designer's primary artifact. Run the PowerShell script, open the sheet, and
review hierarchy / rhythm / contrast / alignment visually.

Usage: python scripts/ui_audit.py <screenshot-dir>
"""
from __future__ import annotations

import sys
from collections import Counter
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

CELL_W = 480
GAP = 10
LABEL_H = 24

PAGE_NAMES = {
    "01-dashboard": "DASHBOARD",
    "02-stock": "STOCK",
    "03-news": "NEWS",
    "04-screener": "SCREENER",
    "05-ai": "AI",
    "06-agents": "MULTI-AGENT",
    "07-research": "RESEARCH",
    "08-quant": "QUANT LAB",
    "09-review": "REVIEW",
    "10-signal": "SIGNALS",
    "11-portfolio": "PORTFOLIO",
    "12-settings": "SETTINGS",
}


def near(a: tuple[int, int, int], b: tuple[int, int, int], tol: int = 10) -> bool:
    return abs(a[0] - b[0]) <= tol and abs(a[1] - b[1]) <= tol and abs(a[2] - b[2]) <= tol


def all_pixels(img: Image.Image) -> list[tuple[int, int, int]]:
    data = img.get_flattened_data() if hasattr(img, "get_flattened_data") else img.getdata()
    return list(data)


def luma(c: tuple[int, int, int]) -> float:
    return 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]


def classify(c: tuple[int, int, int], light: bool) -> str:
    """Return 'bg', 'panel' or 'ink' for one screenshot pixel.

    Light canvas is a blue-grey gradient (#F4F7FC -> #EDF0F5); cards are pure
    white. Subtle blue-grey rows/chips are deliberately treated as canvas so
    the metric measures how much of the viewport carries white panels or ink.
    """
    if light:
        mn, mx = min(c), max(c)
        if mn >= 252:
            return "panel"
        if luma(c) >= 228 and (mx - mn) <= 24 and mn >= 224:
            return "bg"
        return "ink"
    if luma(c) < 19:
        return "bg"
    if luma(c) < 95:
        return "panel"
    return "ink"


def mode_color(pixels, bucket: int = 8) -> tuple[int, int, int]:
    if not pixels:
        return (0, 0, 0)
    counts = Counter((r // bucket, g // bucket, b // bucket) for r, g, b in pixels)
    key, _ = counts.most_common(1)[0]
    return (key[0] * bucket + 4, key[1] * bucket + 4, key[2] * bucket + 4)


def analyse(path: Path) -> dict:
    img = Image.open(path).convert("RGB")
    w, h = img.size
    # The app window is 1920x1038 at 125% DPI (1536 logical width): sidebar is
    # 208 logical px, top titlebar+topbar is ~110 logical px, status bar ~28.
    # Fractions keep the audit usable when screenshots are taken at another
    # window size.
    x0, x1 = int(w * 0.142), int(w * 0.988)
    y0, y1 = int(h * 0.110), int(h * 0.964)
    main = img.crop((x0, y0, x1, y1))
    mw, mh = main.size
    px = all_pixels(main)
    light = sum(luma(c) for c in px[::37]) / max(1, len(px[::37])) > 140

    ink = 0
    panel_px = 0
    non_bg_px = 0
    bg_samples: list[tuple[int, int, int]] = []
    panel_samples: list[tuple[int, int, int]] = []
    row_non_bg = [0] * mh
    for y in range(mh):
        row = px[y * mw : (y + 1) * mw]
        c_non_bg = 0
        for c in row:
            kind = classify(c, light)
            if kind == "bg":
                if len(bg_samples) < 4000 and y % 13 == 0:
                    bg_samples.append(c)
                continue
            non_bg_px += 1
            c_non_bg += 1
            if kind == "panel":
                panel_px += 1
                if len(panel_samples) < 4000 and y % 13 == 0:
                    panel_samples.append(c)
            else:
                ink += 1
        row_non_bg[y] = c_non_bg
    bg = mode_color(bg_samples or px)
    panel = mode_color(panel_samples or px)

    total = mw * mh
    fill_pct = non_bg_px / total * 100
    panel_pct = panel_px / total * 100
    ink_pct = ink / total * 100

    # Longest vertical run of almost-pure-background rows inside the main area.
    longest = 0
    run = 0
    for count in row_non_bg:
        if count < mw * 0.004:
            run += 1
            longest = max(longest, run)
        else:
            run = 0
    # Bottom 20% (of the whole page height) text coverage.
    by0 = int(mh * 0.80)
    bottom_rows = row_non_bg[by0:]
    bottom_non_bg_pct = sum(bottom_rows) / max(1, len(bottom_rows) * mw) * 100

    flags: list[str] = []
    if longest > mh * 0.22:
        flags.append(f"large vertical gap ({longest}px)")
    if fill_pct < 30:
        flags.append("sparse fill")
    if panel_pct > 72:
        flags.append("panel-heavy / low information density")
    if bottom_non_bg_pct < 3:
        flags.append("bottom band uses <3% of width")
    return {
        "page": path.stem,
        "width": w,
        "height": h,
        "bg": "#%02X%02X%02X" % bg,
        "panel": "#%02X%02X%02X" % panel,
        "fill": fill_pct,
        "panel_pct": panel_pct,
        "ink": ink_pct,
        "longest_gap": longest,
        "bottom": bottom_non_bg_pct,
        "flags": flags,
    }


def load_font(size: int):
    for name in ("segoeui.ttf", "arial.ttf", "DejaVuSans.ttf"):
        try:
            return ImageFont.truetype(name, size)
        except OSError:
            continue
    return ImageFont.load_default()


def build_sheet(paths: list[Path], out: Path) -> None:
    first = Image.open(paths[0])
    aspect = first.height / first.width
    cell_h = int(CELL_W * aspect)
    cols = 4
    rows = (len(paths) + cols - 1) // cols
    sheet_w = GAP + cols * (CELL_W + GAP)
    sheet_h = GAP + rows * (cell_h + LABEL_H + GAP)
    sheet = Image.new("RGB", (sheet_w, sheet_h), (17, 23, 34))
    draw = ImageDraw.Draw(sheet)
    font = load_font(13)
    for i, path in enumerate(paths):
        r, c = divmod(i, cols)
        x = GAP + c * (CELL_W + GAP)
        y = GAP + r * (cell_h + LABEL_H + GAP)
        img = Image.open(path).convert("RGB")
        cell = img.resize((CELL_W, cell_h), Image.LANCZOS)
        sheet.paste(cell, (x, y))
        draw.rectangle((x, y + cell_h, x + CELL_W, y + cell_h + LABEL_H), fill=(24, 33, 49))
        draw.text((x + 8, y + cell_h + 4), f"{i + 1:02d}  {PAGE_NAMES.get(path.stem, path.stem)}", fill=(210, 222, 240), font=font)
    sheet.save(out, quality=90)


def main() -> int:
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    out = Path(sys.argv[1])
    paths = sorted(out.glob("*.png"))
    if not paths:
        print(f"no PNGs in {out}", file=sys.stderr)
        return 1
    results = [analyse(p) for p in paths]
    build_sheet(paths, out / "contact-sheet.jpg")

    lines = [
        "# Vernier UI audit",
        "",
        "Generated by `scripts/ui_audit.ps1` + `scripts/ui_audit.py`.",
        "",
        f"Contact sheet: [{out / 'contact-sheet.jpg'}](contact-sheet.jpg)",
        "",
        "| # | Page | Fill % | Panel % | Ink % | Longest bg-only gap | Bottom 20% non-bg | Auto notes |",
        "|---:|---|---:|---:|---:|---:|---:|---|",
    ]
    for i, r in enumerate(results, 1):
        notes = "; ".join(r["flags"]) if r["flags"] else "—"
        lines.append(
            f"| {i} | {r['page']} | {r['fill']:.1f} | {r['panel_pct']:.1f} | {r['ink']:.1f} | {r['longest_gap']}px | {r['bottom']:.1f}% | {notes} |"
        )
    lines += [
        "",
        "Metrics use the main content rectangle (sidebar, top bar and status bar excluded).",
        "Auto notes are hints, not verdicts; review the sheet for hierarchy, spacing rhythm, contrast,",
        "alignment, overflow and empty-state quality.",
        "",
        "Design review checklist:",
        "",
        "- [ ] One clear focal point per page; header and primary action aligned to the same rhythm.",
        "- [ ] No unexplained vertical hole; cards and rails share a 12-14px gutter.",
        "- [ ] Numeric columns use tabular digits and consistent alignment.",
        "- [ ] Text contrast: muted labels stay readable; no 9-10px body copy.",
        "- [ ] Empty states offer one concrete next action; no blank white slabs.",
        "- [ ] Both light and dark themes look intentional (`-Dark` manual pass).",
    ]
    (out / "ui-audit.md").write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"contact sheet: {out / 'contact-sheet.jpg'}")
    print(f"report: {out / 'ui-audit.md'}")
    for i, r in enumerate(results, 1):
        flags = " | " + "; ".join(r["flags"]) if r["flags"] else ""
        print(f"{i:02d} {r['page']:14s} fill={r['fill']:5.1f}% panel={r['panel_pct']:5.1f}% ink={r['ink']:4.1f}% gap={r['longest_gap']:4d}px bottom={r['bottom']:4.1f}%{flags}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
