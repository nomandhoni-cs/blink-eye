#!/usr/bin/env python3
"""Regenerate every raster app/website icon from the one master logo.

Source of truth: ``website/public/newlogo.svg`` (identical copy in
``src/assets/new-icon.svg``). Render it once at high resolution with any
SVG rasterizer (e.g. ``npx sharp -i newlogo.svg -o logo-2048.png resize 2048``,
Inkscape, rsvg-convert), then run:

    python3 scripts/generate-app-icons.py /path/to/logo-2048.png

The artwork is placed at 84% of a square, transparent canvas (standard
app-icon padding) and resized to every size the Tauri bundle, Android, iOS,
the in-app ``<img>`` logos and the website favicon need. ``.ico`` and
``.icns`` containers are written directly (PNG chunks), so no extra tools
are required beyond Pillow.
"""
import struct
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
# Fraction of the canvas the artwork occupies (centred, transparent around).
ARTWORK_FRACTION = 0.84


def padded(master: Image.Image, size: int, fraction: float = ARTWORK_FRACTION) -> Image.Image:
    inner = max(1, round(size * fraction))
    art = master.copy()
    art.thumbnail((inner, inner), Image.LANCZOS)  # fit inside, keep aspect
    canvas = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    canvas.paste(art, ((size - art.width) // 2, (size - art.height) // 2), art)
    return canvas


def save(master: Image.Image, rel: str, size: int | None = None, fraction: float = ARTWORK_FRACTION) -> None:
    path = ROOT / rel
    if size is None:
        raise ValueError(f"explicit size required for {rel}")
    target_size = size
    img = padded(master, target_size, fraction)
    path.parent.mkdir(parents=True, exist_ok=True)
    img.save(path)
    print(f"  {rel} ({target_size}x{target_size})")


def save_ico(master: Image.Image, rel: str) -> None:
    sizes = [(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)]
    # Pillow downscales the saved (largest) image into every listed size.
    padded(master, sizes[-1][0]).save(ROOT / rel, format="ICO", sizes=sizes)
    print(f"  {rel} (ico {sizes})")


def save_icns(master: Image.Image, rel: str) -> None:
    # type -> pixel size. Standard PNG-based ICNS entries (macOS 10.5+).
    entries = {
        b"icp4": 16, b"icp5": 32, b"icp6": 64, b"ic07": 128, b"ic08": 256,
        b"ic09": 512, b"ic10": 1024, b"ic11": 512, b"ic12": 1024, b"ic13": 256,
    }
    body = b""
    for kind, size in entries.items():
        import io

        buf = io.BytesIO()
        padded(master, size).save(buf, format="PNG")
        data = buf.getvalue()
        body += kind + struct.pack(">I", len(data) + 8) + data
    (ROOT / rel).parent.mkdir(parents=True, exist_ok=True)
    (ROOT / rel).write_bytes(b"icns" + struct.pack(">I", len(body) + 8) + body)
    print(f"  {rel} (icns)")


def main() -> None:
    if len(sys.argv) != 2:
        sys.exit("usage: generate-app-icons.py <high-res-render-of-newlogo.svg>")
    master = Image.open(sys.argv[1]).convert("RGBA")
    # The SVG viewBox is 97x100; rasterizers usually fit it into the square
    # canvas, so trim transparent margins before padding for even spacing.
    bbox = master.split()[3].getbbox()
    if bbox:
        master = master.crop(bbox)

    print("Tauri bundle icons:")
    for name, size in [
        ("32x32.png", 32), ("128x128.png", 128), ("128x128@2x.png", 256),
        ("icon.png", 512),
        ("Square30x30Logo.png", 30), ("Square44x44Logo.png", 44),
        ("Square71x71Logo.png", 71), ("Square89x89Logo.png", 89),
        ("Square107x107Logo.png", 107), ("Square142x142Logo.png", 142),
        ("Square150x150Logo.png", 150), ("Square284x284Logo.png", 284),
        ("Square310x310Logo.png", 310), ("StoreLogo.png", 50),
    ]:
        save(master, f"src-tauri/icons/{name}", size)
    # 1024 master kept in the bundle folder (was 1240x1240).
    save(master, "src-tauri/icons/app-icon.png", 1024)
    save_ico(master, "src-tauri/icons/icon.ico")
    save_icns(master, "src-tauri/icons/icon.icns")

    print("In-app logo images:")
    save(master, "src/assets/icon.png", 512)
    save(master, "src/assets/newIcon.png", 512)

    print("Website icons:")
    save(master, "website/app/icon.png", 192)
    save(master, "website/app/apple-icon.png", 192)
    save(master, "website/public/logo.png", 128)
    save_ico(master, "website/public/favicon.ico")

    print("Android launchers:")
    for folder, size, fg in [
        ("mipmap-mdpi", 48, 108), ("mipmap-hdpi", 49, 162),
        ("mipmap-xhdpi", 96, 216), ("mipmap-xxhdpi", 144, 324),
        ("mipmap-xxxhdpi", 192, 432),
    ]:
        save(master, f"src-tauri/icons/android/{folder}/ic_launcher.png", size)
        save(master, f"src-tauri/icons/android/{folder}/ic_launcher_round.png", size)
        # Adaptive-icon foregrounds are masked by Android; keep the glyph
        # inside the safe zone (~66% of the 108dp canvas).
        save(master, f"src-tauri/icons/android/{folder}/ic_launcher_foreground.png", fg, fraction=0.66)

    print("iOS app icons:")
    ios = ROOT / "src-tauri/icons/ios"
    for path in sorted(ios.glob("*.png")):
        w, h = Image.open(path).size
        assert w == h, f"{path} is not square"
        save(master, f"src-tauri/icons/ios/{path.name}", w)

    print("Done. Master artwork:", master.size)


if __name__ == "__main__":
    main()
