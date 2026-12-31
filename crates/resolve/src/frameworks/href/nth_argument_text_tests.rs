// codechi:test zut
use super::nth_argument_text;

// Fork frameworks/expo-router.ts:439-463.
#[test]
fn zut_redirect_second_argument_preserves_leading_space() {
    assert_eq!(nth_argument_text(&["redirect(303, '/login')"], 1, 0, "redirect", 1).as_deref(), Some(" '/login'"));
}

// Fork frameworks/expo-router.ts:439-463,303-326.
#[test]
fn zut_commas_in_nested_call_and_template_are_not_separators() {
    assert_eq!(nth_argument_text(&["redirect(f(1, `a,${b}`), '/login')"], 1, 0, "redirect", 1).as_deref(), Some(" '/login'"));
}

// Fork frameworks/expo-router.ts:439-463.
#[test]
fn zut_call_can_span_lines() {
    assert_eq!(nth_argument_text(&["redirect(", "  303,", "  '/login'", ")"], 1, 0, "redirect", 1).as_deref(), Some("\n  '/login'\n"));
}

// Fork frameworks/expo-router.ts:449; Rust positions are byte offsets.
#[test]
fn zut_non_ascii_before_call_uses_byte_offset() {
    assert_eq!(nth_argument_text(&["é; goto('/x')"], 1, 4, "goto", 0).as_deref(), Some("'/x'"));
}
