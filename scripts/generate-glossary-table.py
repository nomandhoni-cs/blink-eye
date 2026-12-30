#!/usr/bin/env python3
"""Regenerate the feature-name table in docs/readme/GLOSSARY.md.

The table maps every README locale to the feature names exactly as they appear
in the Blink Eye app UI (src/i18n/locales/<locale>.json), so translations stay
in sync with the product instead of drifting.

Usage: python3 scripts/generate-glossary-table.py
The script rewrites the section between the BEGIN/END markers in GLOSSARY.md.
"""

from __future__ import annotations

import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# README locale code -> app locale file (src/i18n/locales/<app>.json).
README_LOCALES: list[tuple[str, str]] = [
    ("en", "en"),
    ("ar", "ar"),
    ("bn", "bn"),
    ("de", "de"),
    ("es", "es-ES"),
    ("fr", "fr"),
    ("hi", "hi"),
    ("id", "id"),
    ("ja", "ja"),
    ("ko", "ko"),
    ("pt", "pt"),
    ("ru", "ru"),
    ("tr", "tr"),
    ("ur", "ur"),
    ("vi", "vi"),
    ("zh", "zh"),
]

# nav.* keys in the app locale files, in display order.
NAV_KEYS: list[tuple[str, str]] = [
    ("dashboard", "Dashboard"),
    ("reminderSettings", "Reminder Settings"),
    ("reminderThemes", "Reminder Themes"),
    ("screenSavers", "Screen Savers"),
    ("usageTime", "Usage Time"),
    ("workdaySetup", "Workday Setup"),
    ("multiMonitor", "Multi-Monitor"),
    ("todoList", "To-do List"),
]

GLOSSARY = ROOT / "docs" / "readme" / "GLOSSARY.md"
BEGIN = "<!-- BEGIN GENERATED FEATURE TABLE -->"
END = "<!-- END GENERATED FEATURE TABLE -->"


def build_table() -> str:
    header = ["README", *[label for _, label in NAV_KEYS], "Strict Mode"]
    lines = ["| " + " | ".join(header) + " |", "|" + "---|" * len(header)]
    for code, app in README_LOCALES:
        data = json.loads((ROOT / "src" / "i18n" / "locales" / f"{app}.json").read_text())
        nav = data.get("nav", {})
        strict = data.get("reminderSettings", {}).get("strictMode") or "—"
        values = [nav.get(key) or "—" for key, _ in NAV_KEYS]
        lines.append(f"| `{code}` | " + " | ".join([*values, strict]) + " |")
    return "\n".join(lines)


def main() -> None:
    text = GLOSSARY.read_text()
    if BEGIN not in text or END not in text:
        raise SystemExit(
            "GLOSSARY.md is missing the "
            f"{BEGIN!r} / {END!r} markers; re-add them around the table."
        )
    start = text.index(BEGIN) + len(BEGIN)
    end = text.index(END)
    text = text[:start] + "\n\n" + build_table() + "\n\n" + text[end:]
    GLOSSARY.write_text(text)
    print(f"updated {GLOSSARY.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
