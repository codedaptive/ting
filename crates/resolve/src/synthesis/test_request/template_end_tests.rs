// codechi:test zut
//! `template_end` (4fdda779 tier-synthesizer.ts:96-119).

use super::template_end;

#[test]
fn zut_template_end_finds_the_closing_backtick() {
    for (source, expected) in [
        ("`abc` rest", 4),
        ("`a\\`b`", 5),
        ("`a${ `in${x}` }b`", 16),
        ("`never", 6),
    ] {
        assert_eq!(template_end(source, 0), expected, "{source}");
    }
}
