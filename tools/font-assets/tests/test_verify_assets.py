"""Negative and positive checks for bundled font-role validation."""

from __future__ import annotations

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from verify_assets import validate_font_roles, validate_m1_icon_subset


class FontRoleValidationTests(unittest.TestCase):
    def test_accepts_the_three_bundled_font_roles(self) -> None:
        styles = """
        --font-body: Inter, sans-serif;
        --font-display: "Space Grotesk", var(--font-body);
        --font-mono: "JetBrains Mono", ui-monospace, monospace;
        """
        validate_font_roles(styles)

    def test_rejects_a_recursive_monospace_fallback(self) -> None:
        styles = """
        --font-body: Inter, sans-serif;
        --font-display: "Space Grotesk", var(--font-body);
        --font-mono: "JetBrains Mono", var(--font-mono);
        """
        with self.assertRaisesRegex(ValueError, "cannot fall back to itself"):
            validate_font_roles(styles)

    def test_rejects_a_missing_display_font(self) -> None:
        styles = """
        --font-body: Inter, sans-serif;
        --font-display: ui-sans-serif, sans-serif;
        --font-mono: "JetBrains Mono", monospace;
        """
        with self.assertRaisesRegex(ValueError, "must include Space Grotesk"):
            validate_font_roles(styles)


class MaterialIconSubsetValidationTests(unittest.TestCase):
    def test_allows_inline_svg_icons_without_font_glyphs(self) -> None:
        component = '''
        export const M1_MATERIAL_ICON_NAMES = [
          "home",
          "cable",
          "play_arrow",
        ] as const;
        '''
        self.assertEqual(
            validate_m1_icon_subset(component, {"play_arrow"}), {"play_arrow"}
        )

    def test_rejects_a_missing_material_symbols_glyph(self) -> None:
        component = 'export const M1_MATERIAL_ICON_NAMES = ["play_arrow"] as const;'
        with self.assertRaisesRegex(ValueError, "play_arrow"):
            validate_m1_icon_subset(component, set())

    def test_rejects_a_component_without_the_icon_name_list(self) -> None:
        with self.assertRaisesRegex(ValueError, "Could not read the M1 icon name list"):
            validate_m1_icon_subset("export const MaterialIcon = () => null;", set())


if __name__ == "__main__":
    unittest.main()
