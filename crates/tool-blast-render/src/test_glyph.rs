//! `test_glyph`: the glyph each area test signal carries.

use tool_blast_radius::AreaTests;

/// The fork's `TEST_GLYPH` (render.ts:50): the glyph carried per area test state.
pub(crate) fn test_glyph(tests: AreaTests) -> &'static str {
    match tests {
        AreaTests::Changed => "✓",
        AreaTests::Stale => "⚠",
        AreaTests::Untested => "✗",
        AreaTests::Na => "–",
    }
}
