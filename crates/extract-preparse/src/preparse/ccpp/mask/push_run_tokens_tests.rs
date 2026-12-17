// codechi:test zut
use super::push_run_tokens;

#[test]
fn one_span_per_macro_with_its_arguments() {
    let code = b"class FOO_API ALIGN_AS(64U) BAR (a(b(c))) Name";
    let mut spans = Vec::new();
    push_run_tokens(&mut spans, code, 6, 42);
    let texts: Vec<&[u8]> = spans.iter().map(|&(s, e)| &code[s..e]).collect();
    assert_eq!(texts, vec![&b"FOO_API"[..], b"ALIGN_AS(64U)", b"BAR (a(b(c)))"]);
}

#[test]
fn arguments_nested_too_deep_are_left_out_of_the_token() {
    let code = b"FOO(a(b(c(d))))";
    let mut spans = Vec::new();
    push_run_tokens(&mut spans, code, 0, code.len());
    assert_eq!(spans[0], (0, 3));
}
