// codechi:test zit
use super::pair_brackets::pair_brackets;
use super::walk_top::walk_top;

#[test]
fn a_bracketed_group_is_jumped_and_angles_only_when_asked() {
    let code = "f(a, b), Vec<u8, i8>, c";
    let close = pair_brackets(code);
    let b = code.as_bytes();
    let comma = |i: usize| b[i] == b',';
    assert_eq!(walk_top(b, 0, b.len(), &close, false, &comma), 7);
    assert_eq!(walk_top(b, 8, b.len(), &close, false, &comma), 15);
    assert_eq!(walk_top(b, 8, b.len(), &close, true, &comma), 20);
}

#[test]
fn a_group_that_runs_past_the_end_ends_the_walk() {
    let code = "a { b, c }";
    let close = pair_brackets(code);
    let b = code.as_bytes();
    assert_eq!(walk_top(b, 0, 5, &close, false, &|i| b[i] == b','), 5);
    assert_eq!(walk_top(b, 0, b.len(), &close, false, &|i| b[i] == b'{'), 2);
}
