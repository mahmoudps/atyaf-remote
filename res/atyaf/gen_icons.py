"""Render every Windows, Android and in-app icon from res/atyaf/atyaf-mark.svg.

Run from the repository root:
    uv run --with cairosvg --with pillow python res/atyaf/gen_icons.py
"""

import io
import shutil
from pathlib import Path

import cairosvg
from PIL import Image, ImageDraw

MARK = Path("res/atyaf/atyaf-mark.svg")
PINK = "#E8366D"


def mark(size: int, color: str = PINK) -> Image.Image:
    svg = MARK.read_text().replace(PINK, color).encode()
    png = cairosvg.svg2png(bytestring=svg, output_width=size, output_height=size)
    return Image.open(io.BytesIO(png)).convert("RGBA")


def icon(size: int, scale: float, color: str = PINK, bg: str | None = None) -> Image.Image:
    """The mark at `scale` of the canvas, centred; `bg` is 'square' or 'circle' in white."""
    canvas = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    if bg:
        # Draw at 4x and downsample for smooth edges.
        big = Image.new("RGBA", (size * 4, size * 4), (0, 0, 0, 0))
        draw = ImageDraw.Draw(big)
        box = (0, 0, size * 4 - 1, size * 4 - 1)
        if bg == "circle":
            draw.ellipse(box, fill="white")
        else:
            draw.rounded_rectangle(box, radius=int(size * 4 * 0.22), fill="white")
        canvas = big.resize((size, size), Image.LANCZOS)
    inner = max(1, round(size * scale))
    m = mark(inner, color)
    canvas.alpha_composite(m, ((size - inner) // 2, (size - inner) // 2))
    return canvas


def ico(path: str, sizes: list[int], scale: float = 0.94) -> None:
    images = [icon(s, scale) for s in sizes]
    images[-1].save(path, format="ICO", sizes=[(s, s) for s in sizes], append_images=images[:-1])


def main() -> None:
    win_sizes = [16, 20, 24, 32, 40, 48, 64, 96, 128, 256]
    ico("res/icon.ico", win_sizes)
    ico("flutter/windows/runner/resources/app_icon.ico", win_sizes)
    ico("res/tray-icon.ico", [32])

    for name, size in [("icon.png", 1024), ("32x32.png", 32), ("64x64.png", 64),
                       ("128x128.png", 128), ("128x128@2x.png", 256)]:
        icon(size, 0.94).save(f"res/{name}")
    shutil.copyfile(MARK, "res/scalable.svg")
    shutil.copyfile(MARK, "flutter/assets/icon.svg")

    android = Path("flutter/android/app/src/main/res")
    for density, launcher in [("mdpi", 48), ("hdpi", 72), ("xhdpi", 96),
                              ("xxhdpi", 144), ("xxxhdpi", 192)]:
        d = android / f"mipmap-{density}"
        icon(launcher, 0.62, bg="square").save(d / "ic_launcher.png")
        icon(launcher, 0.58, bg="circle").save(d / "ic_launcher_round.png")
        # Adaptive foreground: 108dp canvas, the mark inside the 66dp safe zone.
        icon(launcher * 9 // 4, 0.5).save(d / "ic_launcher_foreground.png")
        # Status bar icons are white silhouettes.
        icon(launcher // 2, 0.9, color="#FFFFFF").save(d / "ic_stat_logo.png")


if __name__ == "__main__":
    main()
