// codechi:test zut
use super::opens_parameters::opens_parameters;

#[test]
fn a_body_or_an_arrow_after_the_list_opens_parameters() {
    // 4fdda779 callback-synthesizer.ts:2369, 2493-2504: a return type, then `=>` or `{`.
    assert!(opens_parameters("f(a) {", 1));
    assert!(opens_parameters("(a) => a", 0));
    assert!(opens_parameters("(a): T => a", 0));
}

#[test]
fn calls_control_heads_and_unclosed_lists_do_not() {
    // 4fdda779 callback-synthesizer.ts:2367, 2499-2501.
    assert!(!opens_parameters("f(a);", 1));
    assert!(!opens_parameters("if (a) {", 3));
    assert!(!opens_parameters("while(a) {", 5));
    assert!(!opens_parameters("(a", 0));
}
