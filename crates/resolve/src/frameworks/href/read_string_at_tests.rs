// codechi:test zut
use super::read_string_at;

// Fork frameworks/expo-router.ts:239-253.
#[test]
fn zut_reads_single_quoted_string() {
    assert_eq!(read_string_at("'/login'", 0).as_deref(), Some("/login"));
}

// Fork frameworks/expo-router.ts:239-253.
#[test]
fn zut_reads_escaped_double_quoted_string() {
    assert_eq!(read_string_at(r#""/say/\"hi\"""#, 0).as_deref(), Some("/say/\"hi\""));
}

// Fork frameworks/expo-router.ts:255-279.
#[test]
fn zut_replaces_template_interpolation_with_hole() {
    assert_eq!(read_string_at("`/article/${a}`", 0).as_deref(), Some("/article/\0"));
}

// Fork frameworks/expo-router.ts:280-281.
#[test]
fn zut_non_string_is_not_a_literal() {
    assert_eq!(read_string_at("variable", 0), None);
}

// Fork frameworks/expo-router.ts:239-253; offsets here are UTF-8 bytes.
#[test]
fn zut_non_ascii_before_string_does_not_corrupt_the_offset() {
    assert_eq!(read_string_at("é '/login'", 3).as_deref(), Some("/login"));
}
