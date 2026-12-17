// codechi:test zut
//! `close_paren` (4fdda779 tier-synthesizer.ts:69-94).

use super::close_paren;

#[test]
fn zut_close_paren_balances_skipping_strings_and_templates() {
    for (source, expected) in [
        ("f(a, b)", Some(6)),
        ("f(g(x), \")\")", Some(11)),
        ("f('a\\')b')", Some(9)),
        ("f(`)${g(')')}`)", Some(14)),
        ("f((x)", None),
    ] {
        assert_eq!(close_paren(source, 1), expected, "{source}");
    }
}
