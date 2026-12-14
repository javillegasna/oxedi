"""Contrast check of the design tokens: parses ui/src/tokens.css, resolves each colour token to
its light and dark value and fails when a pair is under its WCAG contrast minimum.

Run: python3 -I tools/tokens/check_tokens.py [tokens.css]
Standard library only. A colour token is a hex colour, light-dark(hex, hex), a var() of another
colour token or a color-mix of one with transparent (a tint, composited over the surface it sits
on); any other token (a font, a size) is not a colour of a pair and is skipped.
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
ALIAS = re.compile(r"^var\(--ox-([a-z0-9-]+)\)$")
TINT = re.compile(r"^color-mix\(in srgb,\s*var\(--ox-([a-z0-9-]+)\)\s+(\d+)%\s*,\s*transparent\)$")

SURFACES = ("surface", "surface-1", "surface-2", "surface-sunk")
SEMANTIC = ("ok", "info", "warn", "error", "adjusted", "neutral")
SYNTAX = tuple(f"syn-{n}" for n in ("seg", "delim", "code", "num", "date", "text"))
LEVELS = tuple(f"lv-{n}" for n in ("interchange", "group", "transaction", "1", "2", "3", "deep"))
# A level's band: its colour as a tint over the panel, under the band's label.
BANDS = tuple(f"{name}-band" for name in LEVELS)
TEXT = ("text", "text-muted", "text-faint", "accent", *SYNTAX)
# The selected row: the accent tint over a panel and over the page.
SELECTED = (("adjusted-bg", "surface-1"), ("adjusted-bg", "surface"))
TEXT_AA = 4.5
NON_TEXT = 3.0


class Pair(NamedTuple):
    fg: str
    bg: str
    minimum: float
    over: str = "surface"  # the surface a translucent bg is composited over


def on(fgs: tuple[str, ...], backs: list[tuple[str, str]], minimum: float) -> list[Pair]:
    """Every foreground on every (background, surface under it)."""
    return [Pair(fg, bg, minimum, over) for fg in fgs for bg, over in backs]


def required_pairs() -> list[Pair]:
    """The pairs that must pass. --ox-line is decorative and is not in the list; every text
    level, link, syntax and semantic colour needs 4.5:1, a control's border or ring 3:1."""
    surfaces = [(surface, "surface") for surface in SURFACES]
    pairs = [Pair("on-accent", "accent", TEXT_AA)]
    pairs += on(TEXT, surfaces + list(SELECTED), TEXT_AA)
    pairs += on(SEMANTIC, surfaces, TEXT_AA)
    pairs += on(("line-strong", "accent", "focus-ring"), surfaces, NON_TEXT)
    # A level colour is text on the page and panel, and a marker on the selected row.
    pairs += on(LEVELS, surfaces[:2], TEXT_AA) + on(LEVELS, list(SELECTED), NON_TEXT)
    pairs += on(("text",), [(band, "surface-1") for band in BANDS], TEXT_AA)
    for name in SEMANTIC:
        # A translucent tint is measured over each surface it can sit on.
        overs = SURFACES if name == "adjusted" else SURFACES[:1]
        pairs += on((name, "text", "text-muted"), [(f"{name}-bg", over) for over in overs], TEXT_AA)
    return pairs


def parse_tokens(css: str) -> tuple[dict[str, dict[str, str]], dict[str, dict[str, tuple[str, float]]]]:
    """Every colour token as {name: {theme: hex}}, and every tint as {name: {theme: (hex, alpha)}}."""
    raw = {name: value.strip() for name, value in DEFINITION.findall(css)}
    colors: dict[str, dict[str, str]] = {}
    tints: dict[str, dict[str, tuple[str, float]]] = {}
    for name, value in raw.items():
        split = SPLIT.match(value)
        if split:
            colors[name] = dict(zip(THEMES, split.groups()))
        elif PLAIN.match(value):
            colors[name] = {theme: value for theme in THEMES}
    for name, value in raw.items():
        alias, tint = ALIAS.match(value), TINT.match(value)
        if alias and alias.group(1) in colors:
            colors[name] = colors[alias.group(1)]
        elif tint and tint.group(1) in colors:
            alpha = int(tint.group(2)) / 100
            tints[name] = {theme: (colors[tint.group(1)][theme], alpha) for theme in THEMES}
    return colors, tints


def composite(fg: str, alpha: float, bg: str) -> str:
    """fg at the given opacity over bg, as a hex colour."""
    mixed = (round(int(fg[i:i + 2], 16) * alpha + int(bg[i:i + 2], 16) * (1 - alpha)) for i in (1, 3, 5))
    return "#" + "".join(f"{c:02x}" for c in mixed)


def channel(value: int) -> float:
    c = value / 255
    return c / 12.92 if c <= 0.03928 else ((c + 0.055) / 1.055) ** 2.4


def luminance(hex_color: str) -> float:
    r, g, b = (channel(int(hex_color[i:i + 2], 16)) for i in (1, 3, 5))
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


def ratio(a: str, b: str) -> float:
    hi, lo = sorted((luminance(a), luminance(b)), reverse=True)
    return (hi + 0.05) / (lo + 0.05)


def measure(css_tokens: tuple, pair: Pair, theme: str) -> tuple[str, float | None]:
    """One line of the report and the ratio, or None when a token of the pair is missing."""
    colors, tints = css_tokens
    absent = [n for n in (pair.fg, pair.bg, pair.over) if n not in colors and n not in tints]
    if absent:
        return f"{theme}: --ox-{absent[0]} is not defined as a colour", None
    label = f"--ox-{pair.bg}"
    if pair.bg in tints:
        source, alpha = tints[pair.bg][theme]
        back = composite(source, alpha, colors[pair.over][theme])
        label += f" over --ox-{pair.over}"
    else:
        back = colors[pair.bg][theme]
    value = ratio(colors[pair.fg][theme], back)
    return f"{theme}: --ox-{pair.fg} on {label} {value:.2f}:1 (minimum {pair.minimum}:1)", value


def check(css: str) -> tuple[list[str], list[str]]:
    """The report of every pair in each theme, and the failures among them."""
    tokens = parse_tokens(css)
    report: list[str] = []
    failures: list[str] = []
    for theme in THEMES:
        for pair in required_pairs():
            line, value = measure(tokens, pair, theme)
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
