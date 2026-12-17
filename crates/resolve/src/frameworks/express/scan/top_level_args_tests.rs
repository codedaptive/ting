// codechi:test zut
use super::top_level_args::top_level_args;

// Fork express.ts:470-502.
#[test]
fn zut_splits_only_at_top_level_for_all_brackets() {
    assert_eq!(
        top_level_args("a, f(b,c), [d,e], {x:y,z:w}"),
        vec![(0, "a"), (2, " f(b,c)"), (10, " [d,e]"), (17, " {x:y,z:w}")]
    );
}

// Fork express.ts:475-484.
#[test]
fn zut_skips_quoted_commas_and_escaped_quotes() {
    assert_eq!(
        top_level_args("'a\\',b',\"c,d\",`e,f`"),
        vec![(0, "'a\\',b'"), (8, "\"c,d\""), (14, "`e,f`")]
    );
}

// Fork express.ts:485-492.
#[test]
fn zut_skips_type_arguments_before_call_including_nested_generics() {
    assert_eq!(top_level_args("wrap<A, B>(x), end"), vec![(0, "wrap<A, B>(x)"), (14, " end")]);
    assert_eq!(top_level_args("f<A<B, C>, D>(x),z"), vec![(0, "f<A<B, C>, D>(x)"), (17, "z")]);
}

// Fork express.ts:485-502.
#[test]
fn zut_non_call_angle_brackets_do_not_hide_commas() {
    assert_eq!(top_level_args("a < b,c > d"), vec![(0, "a < b"), (6, "c > d")]);
}

// Fork express.ts:470-502.
#[test]
fn zut_offsets_are_bytes_and_empty_arguments_are_retained() {
    assert_eq!(top_level_args(" '日本',x,"), vec![(0, " '日本'"), (10, "x"), (12, "")]);
    assert_eq!(top_level_args(""), vec![(0, "")]);
}
