// codechi:test zut
//! `shlex_split`: words, quoted words and escapes (import-resolver.ts:1792-1823).

use super::shlex_split::shlex_split;

#[test]
fn whitespace_separates_words() {
    assert_eq!(shlex_split("  cc\t-Iinc   -c x.c "), ["cc", "-Iinc", "-c", "x.c"]);
}

#[test]
fn double_quotes_hold_spaces_and_take_escapes() {
    assert_eq!(shlex_split(r#"cc -I "a b" "say \"hi\"""#), ["cc", "-I", "a b", r#"say "hi""#]);
}

#[test]
fn single_quotes_hold_spaces_and_no_escapes() {
    assert_eq!(shlex_split(r"cc 'a \ b'"), ["cc", r"a \ b"]);
}

#[test]
fn a_quote_inside_a_word_is_kept() {
    assert_eq!(shlex_split(r#"-I"x y""#), [r#"-I"x"#, r#"y""#]);
}

#[test]
fn an_unclosed_quote_runs_to_the_end() {
    assert_eq!(shlex_split(r#"cc "open end"#), ["cc", "open end"]);
}

#[test]
fn an_empty_command_has_no_words() {
    assert!(shlex_split("   ").is_empty());
}
