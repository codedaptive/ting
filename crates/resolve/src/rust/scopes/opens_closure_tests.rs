// codechi:test zut
use super::opens_closure::opens_closure;

fn at_bar(code: &str) -> bool {
    opens_closure(code.as_bytes(), code.find('|').unwrap_or(0))
}

#[test]
fn a_bar_where_an_expression_starts_opens_a_closure() {
    for code in ["f(|x| x)", "let g = |x| x;", "move |x| x", "a => |x| x", "x: |y| y", "|x| x"] {
        assert!(at_bar(code), "{code}");
    }
}

#[test]
fn a_bar_after_an_operand_is_an_or() {
    for code in ["a | b", "Some(x) | None", "x:: |y|", "remove |x|"] {
        assert!(!at_bar(code), "{code}");
    }
}
