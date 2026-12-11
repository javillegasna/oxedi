"""Contrast check of the design tokens: parses ui/src/tokens.css, resolves each colour token to
its light and dark value and fails when a pair is under its WCAG contrast minimum.

Run: python3 -I tools/tokens/check_tokens.py [tokens.css]
Standard library only. A colour token is a hex colour or light-dark(hex, hex); a token that is
not one of those (a font, a size, the translucent mark) is not a colour of a pair and is skipped.
"""

import re
import sys
from pathlib import Path
from typing import NamedTuple

THEMES = ("light", "dark")
HEX = r"#[0-9a-fA-F]{6}"
DEFINITION = re.compile(r"--ox-([a-z0-9-]+)\s*:\s*([^;]+);")
SPLIT = re.compile(rf"^light-dark\(\s*({HEX})\s*,\s*({HEX})\s*\)$")
PLAIN = re.compile(rf"^{HEX}$")

SURFACES = ("surface", "surface-1", "surface-2")
SEMANTIC = ("ok", "info", "warn", "error")
TEXT_AA = 4.5
NON_TEXT = 3.0


class Pair(NamedTuple):
    fg: str
    bg: str
    minimum: float


def required_pairs() -> list[Pair]:
    """The pairs that must pass. --ox-line is decorative and is not in the list;
    --ox-text-faint (placeholder, disabled) needs the 3:1 of non-text contrast; --ox-accent
    is link text, so it needs 4.5:1 on the surfaces."""
    pairs = [Pair("on-accent", "accent", TEXT_AA)]
    for surface in SURFACES:
        pairs += [Pair(fg, surface, TEXT_AA) for fg in ("text", "text-muted", "accent", *SEMANTIC)]
        pairs += [Pair(fg, surface, NON_TEXT) for fg in ("text-faint", "line-strong", "focus-ring")]
    for name in SEMANTIC:
        pairs += [Pair(fg, f"{name}-bg", TEXT_AA) for fg in (name, "text", "text-muted")]
    return pairs


def parse_colors(css: str) -> dict[str, dict[str, str]]:
    """Every colour token as {name: {theme: hex}}."""
    colors: dict[str, dict[str, str]] = {}
    for name, raw in DEFINITION.findall(css):
        value = raw.strip()
        split = SPLIT.match(value)
        if split:
            colors[name] = dict(zip(THEMES, split.groups()))
        elif PLAIN.match(value):
            colors[name] = {theme: value for theme in THEMES}
    return colors


def channel(value: int) -> float:
    c = value / 255
    return c / 12.92 if c <= 0.03928 else ((c + 0.055) / 1.055) ** 2.4


def luminance(hex_color: str) -> float:
    r, g, b = (channel(int(hex_color[i:i + 2], 16)) for i in (1, 3, 5))
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


def ratio(a: str, b: str) -> float:
    hi, lo = sorted((luminance(a), luminance(b)), reverse=True)
    return (hi + 0.05) / (lo + 0.05)


def measure(colors: dict[str, dict[str, str]], pair: Pair, theme: str) -> tuple[str, float | None]:
    """One line of the report and the ratio, or None when a token of the pair is missing."""
    absent = [n for n in (pair.fg, pair.bg) if n not in colors]
    if absent:
        return f"{theme}: --ox-{absent[0]} is not defined as a colour", None
    value = ratio(colors[pair.fg][theme], colors[pair.bg][theme])
    return f"{theme}: --ox-{pair.fg} on --ox-{pair.bg} {value:.2f}:1 (minimum {pair.minimum}:1)", value


def check(css: str) -> tuple[list[str], list[str]]:
    """The report of every pair in each theme, and the failures among them."""
    colors = parse_colors(css)
    report: list[str] = []
    failures: list[str] = []
    for theme in THEMES:
        for pair in required_pairs():
            line, value = measure(colors, pair, theme)
            report.append(line)
            if value is None or value < pair.minimum:
                failures.append(line)
    return report, sorted(set(failures))


def main(argv: list[str]) -> int:
    default = Path(__file__).resolve().parents[2] / "ui" / "src" / "tokens.css"
    path = Path(argv[1]) if len(argv) > 1 else default
    report, failures = check(path.read_text(encoding="utf-8"))
    print("\n".join(report))
    for line in failures:
        print(f"FAIL {line}", file=sys.stderr)
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
