// codechi:test zit
use super::block_at::block_at;
use super::brace_events::brace_events;
use super::pair_brackets::pair_brackets;

#[test]
fn the_innermost_block_around_an_offset() {
    let code = "a { b { c } d } e {";
    let (events, open) = brace_events(code.as_bytes());
    let close = pair_brackets(code);
    let at = |o| block_at(&events, &open, &close, code.len(), o);
    assert_eq!(at(0), None);
    assert_eq!(at(4), Some((2, 14)));
    assert_eq!(at(8), Some((6, 10)));
    assert_eq!(at(12), Some((2, 14)));
    assert_eq!(at(16), None);
    assert_eq!(at(19), Some((18, 19)));
}
