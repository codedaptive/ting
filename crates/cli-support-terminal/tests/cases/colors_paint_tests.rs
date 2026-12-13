use cli_support_terminal::PLAIN_COLORS;

#[test]
fn plain_paint_preserves_text() {
    assert_eq!(PLAIN_COLORS.paint(PLAIN_COLORS.green, "ok"), "ok");
}

#[test]
fn paint_uses_the_supplied_code_and_receivers_reset() {
    let mut colors = PLAIN_COLORS;
    colors.reset = "</>";
    assert_eq!(colors.paint("<custom>", ""), "<custom></>");
}
