"""Tests of check_tokens.py: a passing sheet, failing pairs of each group, a missing token and a
theme value that is not a colour."""

import sys
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parent.parent / "check_tokens.py"
sys.path.insert(0, str(SCRIPT.parent))
import check_tokens  # noqa: E402

REAL = SCRIPT.parents[2] / "ui" / "src" / "tokens.css"


def sheet(overrides: dict[str, str]) -> str:
    """A small sheet that passes in both themes, with some tokens replaced or removed (None)."""
    tokens = {"accent": "#1a56c4, #adc6ff", "on-accent": "#ffffff, #002e6a",
              "text": "#101010, #f0f0f0", "text-muted": "#303030, #d0d0d0",
              "text-faint": "#505050, #a0a0a0", "line-strong": "#505050, #a0a0a0",
              "focus-ring": "#1a56c4, #adc6ff", "surface": "#ffffff, #101010",
              "surface-1": "#ffffff, #101010", "surface-2": "#f4f4f4, #181818",
              "surface-sunk": "#f4f4f4, #181818"}
    for name in check_tokens.SYNTAX + check_tokens.LEVELS:
        tokens[name] = "#202020, #f8f8f8"
    for name in check_tokens.SEMANTIC:
        tokens[name] = "#202020, #f8f8f8"
        tokens[f"{name}-bg"] = "#ffffff, #101010"
    tokens.pop("adjusted-bg")
    tokens["adjusted"] = "#202020, #f8f8f8"
    tokens.update(overrides)
    lines = [f"--ox-{n}: light-dark({v});" for n, v in tokens.items() if v is not None]
    lines.append("--ox-adjusted-bg: color-mix(in srgb, var(--ox-adjusted) 12%, transparent);")
    lines += [f"--ox-{name}-band: color-mix(in srgb, var(--ox-{name}) 18%, transparent);" for name in check_tokens.LEVELS]
    return ":root { " + " ".join(lines) + " }"


class CheckTokens(unittest.TestCase):
    def test_a_passing_sheet_has_no_failure(self) -> None:
        report, failures = check_tokens.check(sheet({}))
        self.assertEqual(failures, [])
        self.assertTrue(report)

    def test_a_failing_pair_names_theme_pair_ratio_and_minimum(self) -> None:
        _, failures = check_tokens.check(sheet({"text-muted": "#303030, #202020"}))
        self.assertIn("dark: --ox-text-muted on --ox-surface 1.17:1 (minimum 4.5:1)", failures)

    def test_a_missing_token_is_a_failure(self) -> None:
        _, failures = check_tokens.check(sheet({"line-strong": None}))
        self.assertIn("light: --ox-line-strong is not defined as a colour", failures)

    def test_a_missing_surface_under_a_tint_is_a_failure(self) -> None:
        _, failures = check_tokens.check(sheet({"surface-sunk": None}))
        self.assertIn("dark: --ox-surface-sunk is not defined as a colour", failures)

    def test_faint_text_needs_the_text_minimum(self) -> None:
        _, failures = check_tokens.check(sheet({"text-faint": "#808080, #a0a0a0"}))
        self.assertIn("light: --ox-text-faint on --ox-surface 3.95:1 (minimum 4.5:1)", failures)

    def test_syntax_colours_are_text_on_the_selected_row(self) -> None:
        _, failures = check_tokens.check(sheet({"syn-date": "#202020, #606060"}))
        self.assertIn("dark: --ox-syn-date on --ox-adjusted-bg over --ox-surface-1 "
                      "2.22:1 (minimum 4.5:1)", failures)

    def test_a_level_colour_is_text_on_panels_and_a_marker_on_the_selected_row(self) -> None:
        _, failures = check_tokens.check(sheet({"lv-2": "#202020, #404040"}))
        self.assertIn("dark: --ox-lv-2 on --ox-surface-1 1.84:1 (minimum 4.5:1)", failures)
        self.assertIn("dark: --ox-lv-2 on --ox-adjusted-bg over --ox-surface "
                      "1.35:1 (minimum 3.0:1)", failures)

    def test_a_band_tint_carries_body_text_over_the_panel(self) -> None:
        _, failures = check_tokens.check(sheet({"text": "#c0c0c0, #f0f0f0"}))
        self.assertTrue(any(line.startswith("light: --ox-text on --ox-lv-1-band over --ox-surface-1") for line in failures))

    def test_a_theme_with_one_value_is_not_a_colour(self) -> None:
        _, failures = check_tokens.check(sheet({"focus-ring": "#1a56c4"}))
        self.assertIn("dark: --ox-focus-ring is not defined as a colour", failures)

    def test_an_alias_takes_the_value_of_its_token(self) -> None:
        colors, _ = check_tokens.parse_tokens(":root { --ox-a: #112233; --ox-b: var(--ox-a); }")
        self.assertEqual(colors["b"], {"light": "#112233", "dark": "#112233"})

    def test_a_tint_is_composited_over_the_surface_it_sits_on(self) -> None:
        self.assertEqual(check_tokens.composite("#000000", 0.5, "#ffffff"), "#808080")
        report, _ = check_tokens.check(sheet({}))
        self.assertIn("light: --ox-adjusted on --ox-adjusted-bg over --ox-surface-1 "
                      "12.81:1 (minimum 4.5:1)", report)

    def test_a_tint_that_is_too_faint_for_its_text_fails(self) -> None:
        _, failures = check_tokens.check(sheet({"adjusted": "#b0b0b0, #606060"}))
        self.assertTrue(any("--ox-adjusted on --ox-adjusted-bg over --ox-surface-1" in f for f in failures))

    def test_the_real_tokens_pass(self) -> None:
        _, failures = check_tokens.check(REAL.read_text(encoding="utf-8"))
        self.assertEqual(failures, [])


if __name__ == "__main__":
    unittest.main()
