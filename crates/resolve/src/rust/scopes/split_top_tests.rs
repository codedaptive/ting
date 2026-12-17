// codechi:test zit
use super::pair_brackets::pair_brackets;
use super::split_top::split_top;

#[test]
fn commas_inside_brackets_part_nothing_and_a_trailing_comma_adds_no_span() {
    let code = "(a, (b, c), d, )";
    let close = pair_brackets(code);
    let spans = split_top(code.as_bytes(), 1, 15, &close, false);
    let texts: Vec<&str> = spans.iter().map(|&(a, b)| code[a..b].trim()).collect();
    assert_eq!(texts, ["a", "(b, c)", "d"]);
}

#[test]
fn with_angles_a_generic_argument_list_is_one_span() {
    let code = "x: HashMap<K, V>, y: u8";
    let close = pair_brackets(code);
    assert_eq!(split_top(code.as_bytes(), 0, code.len(), &close, true).len(), 2);
    assert_eq!(split_top(code.as_bytes(), 0, code.len(), &close, false).len(), 3);
}
