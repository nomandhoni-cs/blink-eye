#!/usr/bin/env python3
"""Slop-check the project documentation with the Slop Sans rule lists.

Slop Sans (https://github.com/context-dot-dev/slopsans, by Michael Ryaboy /
Context.dev) is a font that underlines AI-cliche phrases using OpenType
contextual alternates. The font's phrase rules live in `source/phrases.txt`
(templated rules with {a|b} alternations) and `source/cues.txt` (mined fixed
phrases). This script expands those same rules into regexes and scans the
documentation, so text edits can be judged and re-judged without installing
the font. Rules are vendored in scripts/slop-rules/ with attribution.

On top of the English rules, a small curated list of stock words is checked
for each translated README (the equivalent cliche vocabulary per language).

Usage:
    python3 scripts/slop-check.py            # scan, print hits, exit 1 on hits
    python3 scripts/slop-check.py --quiet    # only summary counts

Lines carrying an inline `<!-- slop-ok -->` marker are skipped: use it where a
flagged phrase is quoted on purpose (for example the blog style guide's banned
phrasing list).
"""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RULES = ROOT / "scripts" / "slop-rules"

# Directories whose Markdown is not authored here (vendored upstream docs,
# build output, tooling): their copy is out of scope for this audit.
EXCLUDED_DIRS = {
    ".git",
    ".demo",
    ".venv",
    "coverage",
    "dist",
    "node_modules",
    "target",
    "src/components/backgrounds/react-bits",  # vendored react-bits docs
}

# Curated stock words for the translated READMEs (English rules only cover
# English). Each entry is a cliche-marketing marker in that language; hits are
# reviewed manually before rewriting.
MULTILINGUAL_STOCK: dict[str, list[str]] = {
    "ar": ["بسلاسة", "بلا جهد", "أطلق العنان", "ثوري"],
    "bn": ["নির্বিঘ্ন", "বিপ্লবী", "সম্ভাবনা মুক্ত"],
    "de": ["nahtlos", "mühelos", "revolutionier", "bahnbrechend", "hochmodern"],
    "es": ["sin esfuerzo", "de vanguardia", "revolucion", "a la perfección"],
    "fr": ["sans effort", "de pointe", "révolutionn", "en toute transparence"],
    "hi": ["निर्बाध", "क्रांतिकारी"],
    "id": ["mulus", "revolusioner", "membuka potensi"],
    "ja": ["シームレス", "革新的", "ワンランク上", "潜在能力"],
    "ko": ["원활한", "혁신적인", "잠재력"],
    "pt": ["sem esforço", "de ponta", "revolucion"],
    "ru": ["бесшов", "без усилий", "революцион"],
    "tr": ["kusursuz", "zahmetsiz", "devrim niteliğinde", "çığır açan"],
    "ur": ["بلا رکاوٹ", "انقلابی"],
    "vi": ["liền mạch", "đột phá", "cách mạng hóa"],
    "zh": ["无缝", "赋能", "释放潜力", "革命性"],
}


def scan_files() -> list[str]:
    """Every authored Markdown file in the repository."""
    excluded = [tuple(d.split("/")) for d in EXCLUDED_DIRS]
    found: list[str] = []
    for path in sorted(ROOT.rglob("*.md")):
        parts = path.relative_to(ROOT).parts
        if any(
            parts[i : i + len(segs)] == segs
            for segs in excluded
            for i in range(len(parts) - len(segs) + 1)
        ):
            continue
        found.append(path.relative_to(ROOT).as_posix())
    return found


def template_to_regex(line: str) -> re.Pattern | None:
    """Convert one Slop Sans rule line into a case-insensitive regex."""
    parts: list[str] = []
    i = 0
    while i < len(line):
        if line[i] == "{":
            end = line.index("}", i)
            alts = [re.escape(a) for a in line[i + 1 : end].split("|")]
            parts.append("(?:" + "|".join(alts) + ")")
            i = end + 1
        else:
            j = line.find("{", i)
            j = j if j != -1 else len(line)
            parts.append(re.escape(line[i:j]))
            i = j
    pattern = "".join(parts)
    if not pattern:
        return None
    if pattern[0].isalnum():
        pattern = r"\b" + pattern
    if pattern[-1].isalnum():
        pattern += r"\b"
    try:
        return re.compile(pattern, re.IGNORECASE)
    except re.error as exc:
        print(f"skipping unusable rule: {line[:60]!r} ({exc})", file=sys.stderr)
        return None


def load_rules() -> list[tuple[str, re.Pattern]]:
    rules: list[tuple[str, re.Pattern]] = []
    for name in ("phrases.txt", "cues.txt"):
        for line in (RULES / name).read_text().splitlines():
            line = line.strip()
            if line and not line.startswith("#"):
                compiled = template_to_regex(line)
                if compiled:
                    rules.append((name + ": " + line[:70], compiled))
    return rules


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--quiet", action="store_true")
    args = parser.parse_args()

    rules = load_rules()
    scan_files_list = scan_files()
    hits: list[tuple[str, int, str, str]] = []
    for rel in scan_files_list:
        path = ROOT / rel
        if not path.exists():
            print(f"missing file: {rel}", file=sys.stderr)
            continue
        text = path.read_text()
        extra: list[str] = []
        m = re.search(r"README\.([a-z-]+)\.md$", rel)
        if rel == "README.md":
            extra = MULTILINGUAL_STOCK.get("en", [])
        elif m:
            extra = MULTILINGUAL_STOCK.get(m.group(1), [])
        compiled_extra = [(w, re.compile(re.escape(w), re.IGNORECASE)) for w in extra]
        for lineno, line in enumerate(text.splitlines(), 1):
            if "slop-ok" in line:
                continue
            for label, rx in rules:
                for match in rx.finditer(line):
                    hits.append((rel, lineno, match.group(0), label))
            for word, rx in compiled_extra:
                for match in rx.finditer(line):
                    hits.append((rel, lineno, match.group(0), f"stock[{rel}]: {word}"))

    by_file: dict[str, int] = {}
    for rel, _, _, _ in hits:
        by_file[rel] = by_file.get(rel, 0) + 1
    print(f"rules: {len(rules)} from Slop Sans + {sum(len(v) for v in MULTILINGUAL_STOCK.values())} stock words")
    print(f"files scanned: {len(scan_files_list)}")
    print(f"hits: {len(hits)}")
    for rel in scan_files_list:
        print(f"  {by_file.get(rel, 0):3}  {rel}")
    if hits and not args.quiet:
        print("\nhits:")
        for rel, lineno, found, label in hits:
            snippet = label.replace("\n", " ")[:110]
            print(f"  {rel}:{lineno}  {found!r}  <-  {snippet}")
    return 1 if hits else 0


if __name__ == "__main__":
    sys.exit(main())
