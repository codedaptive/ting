// codechi:test zut
use super::saved_line::saved_line;

#[test]
fn saved_line_groups_thousands_with_commas() {
    let rows = [
        (0, "[ccting] saved ≈ 0 tokens (estimate)"),
        (999, "[ccting] saved ≈ 999 tokens (estimate)"),
        (1000, "[ccting] saved ≈ 1,000 tokens (estimate)"),
        (540_250, "[ccting] saved ≈ 540,250 tokens (estimate)"),
        (1_234_567, "[ccting] saved ≈ 1,234,567 tokens (estimate)"),
    ];
    for (tokens_saved, expected) in rows {
        assert_eq!(saved_line(tokens_saved), expected, "{tokens_saved}");
    }
}
