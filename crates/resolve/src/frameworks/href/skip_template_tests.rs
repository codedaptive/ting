// codechi:test zut
use super::skip_template::skip_template;

// Fork frameworks/expo-router.ts:200-222.
#[test]
fn zut_finds_closing_backtick() {
    assert_eq!(skip_template("`/a` + x", 0), 3);
}

// Fork frameworks/expo-router.ts:209-218: a backtick inside `${…}` belongs to a nested template.
#[test]
fn zut_skips_nested_template_in_interpolation() {
    assert_eq!(skip_template("`/a/${`b`}`", 0), 10);
}

// Fork frameworks/expo-router.ts:204-207.
#[test]
fn zut_escaped_backtick_does_not_close() {
    assert_eq!(skip_template(r"`a\`b`", 0), 5);
}

// Fork frameworks/expo-router.ts:221.
#[test]
fn zut_unclosed_template_runs_to_end() {
    assert_eq!(skip_template("`é", 0), 3);
}
