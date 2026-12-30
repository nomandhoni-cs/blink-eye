#!/usr/bin/env python3
"""Generate the localized download-button SVG badges used by the READMEs.

Every badge is a two-line pill button in the Blink Eye brand style:
top line  = localized call to action ("Download for Windows")
bottom line = platform name, always rendered in Latin script.

Usage: python3 scripts/generate-readme-badges.py
Writes: docs/readme/img/badge-download-{windows,macos,linux}.svg (English master)
       plus one file per extra locale: badge-download-windows.<locale>.svg etc.
"""

from __future__ import annotations

from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "docs" / "readme" / "img"

# ---------------------------------------------------------------- brand tokens
GRAD_TOP = "#ff80b5"  # Blink Eye pink (matches the website gradient)
GRAD_BTM = "#fe4c55"  # Blink Eye red
TXT = "#ffffff"
SUB = "#ffffff"

# Font stack: platform fonts first, then CJK/Arabic/Devanagari/Thai fallbacks so
# every locale renders with its own system font before falling back to Arial.
FONT = (
    "-apple-system,BlinkMacSystemFont,'Segoe UI','Noto Sans',Roboto,Helvetica,"
    "Arial,'Noto Sans SC','Noto Sans JP','Noto Sans KR','Noto Sans Arabic',"
    "'Noto Sans Devanagari','Noto Sans Thai',sans-serif"
)

W, H = 258, 92
RX = 18

# Windows = classic four panes (public domain shape, as used by quiet-md).
WINDOWS_PATH = (
    "M0 0h11.2v11.2H0zM12.8 0H24v11.2H12.8zM0 12.8h11.2V24H0zM12.8 12.8H24V24H12.8z"
)
# Apple logo path (simple-icons, CC0).
APPLE_PATH = (
    "M12.152 6.896c-.948 0-2.415-1.078-3.96-1.04-2.04.027-3.91 1.183-4.961 "
    "3.014-2.117 3.675-.546 9.103 1.519 12.09 1.013 1.454 2.208 3.09 3.792 "
    "3.039 1.52-.065 2.09-.987 3.935-.987 1.831 0 2.35.987 3.96.948 1.637-.026 "
    "2.676-1.48 3.676-2.948 1.156-1.688 1.636-3.325 1.662-3.415-.039-.013-3.182"
    "-1.221-3.22-4.857-.026-3.04 2.48-4.494 2.597-4.559-1.429-2.09-3.623-2.324"
    "-4.39-2.376-2-.156-3.675 1.09-4.61 1.09zM15.53 3.83c.843-1.012 1.4-2.427 "
    "1.245-3.83-1.207.052-2.662.805-3.532 1.818-.78.896-1.454 2.338-1.273 "
    "3.714 1.338.104 2.715-.688 3.559-1.701"
)
# Tux path (simple-icons, CC0).
LINUX_PATH = open(Path(__file__).parent / "linux-icon-path.txt").read().strip()

LAYOUT = {
    "windows": {"icon": f'<path d="{WINDOWS_PATH}"/>', "scale": 1.15},
    "macos": {
        "icon": f'<path transform="scale(1.5)" d="{APPLE_PATH}"/>',
        "scale": 1.0,
    },
    "linux": {
        "icon": f'<path transform="scale(1.02)" d="{LINUX_PATH}"/>',
        "scale": 1.0,
    },
}


def badge(locale: str, platform: str, cta: str, name: str) -> str:
    """Render one pill button SVG for a locale/platform pair."""
    ico = LAYOUT[platform]
    x_text = 84
    suffix = "" if locale == "en" else f".{locale}"
    return f"""<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}" role="img" aria-label="{cta} {name}">
  <defs>
    <linearGradient id="g" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="{GRAD_TOP}"/>
      <stop offset="1" stop-color="{GRAD_BTM}"/>
    </linearGradient>
  </defs>
  <rect x="0.5" y="0.5" width="{W - 1}" height="{H - 1}" rx="{RX}" fill="url(#g)" stroke="{GRAD_BTM}"/>
  <rect x="1.5" y="1.5" width="{W - 3}" height="43" rx="{RX - 1}" fill="#fff" opacity="0.08"/>
  <g transform="translate(27 25) scale({ico['scale']})" fill="{TXT}">{ico['icon']}</g>
  <text x="{x_text}" y="38" fill="{SUB}" fill-opacity="0.78" font-family="{FONT}" font-size="14.5" font-weight="500">{cta}</text>
  <text x="{x_text}" y="68" fill="{TXT}" font-family="{FONT}" font-size="24" font-weight="700" letter-spacing="0.3">{name}</text>
</svg>
"""


# ---------------------------------------------------------------------------
# Copy per locale. CTA lines stay short so they never overflow the 174 px text
# area; where the natural phrase would be too long, the English verb is kept
# (see docs/readme/GLOSSARY.md) — that is also how the app UI behaves.
# ---------------------------------------------------------------------------
LOCALES: dict[str, dict[str, str]] = {
    "en": {"windows": "Download for", "macos": "Download for", "linux": "Download for"},
    "ar": {"windows": "تنزيل لـ", "macos": "تنزيل لـ", "linux": "تنزيل لـ"},
    "bn": {"windows": "ডাউনলোড করুন", "macos": "ডাউনলোড করুন", "linux": "ডাউনলোড করুন"},
    "de": {"windows": "Herunterladen für", "macos": "Herunterladen für", "linux": "Herunterladen für"},
    "es": {"windows": "Descargar para", "macos": "Descargar para", "linux": "Descargar para"},
    "fr": {"windows": "Télécharger pour", "macos": "Télécharger pour", "linux": "Télécharger pour"},
    "hi": {"windows": "डाउनलोड करें", "macos": "डाउनलোड करें", "linux": "डाउनलोड करें"},
    "id": {"windows": "Unduh untuk", "macos": "Unduh untuk", "linux": "Unduh untuk"},
    "ja": {"windows": "ダウンロード", "macos": "ダウンロード", "linux": "ダウンロード"},
    "ko": {"windows": "다운로드", "macos": "다운로드", "linux": "다운로드"},
    "pt": {"windows": "Baixar para", "macos": "Baixar para", "linux": "Baixar para"},
    "ru": {"windows": "Скачать для", "macos": "Скачать для", "linux": "Скачать для"},
    "tr": {"windows": "İndir", "macos": "İndir", "linux": "İndir"},
    "ur": {"windows": "ڈاؤن لوڈ کریں", "macos": "ڈاؤن لوڈ کریں", "linux": "ڈاؤن لوڈ کریں"},
    "vi": {"windows": "Tải xuống cho", "macos": "Tải xuống cho", "linux": "Tải xuống cho"},
    "zh": {"windows": "下载", "macos": "下载", "linux": "下载"},
}

PLATFORM_LABEL = {"windows": "Windows", "macos": "macOS", "linux": "Linux"}


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    for locale, ctas in LOCALES.items():
        for platform, cta in ctas.items():
            suffix = "" if locale == "en" else f".{locale}"
            path = OUT / f"badge-download-{platform}{suffix}.svg"
            path.write_text(badge(locale, platform, cta, PLATFORM_LABEL[platform]))
            print(f"wrote {path.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
