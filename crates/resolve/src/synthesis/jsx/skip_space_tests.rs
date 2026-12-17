// codechi:test zut
use super::skip_space::skip_space;

#[test]
fn walks_forward_past_spaces_tabs_and_newlines() {
    // 4fdda779 callback-synthesizer.ts:2550-2553.
    assert_eq!(skip_space("a  \t\nb", 1, 1), 5);
    assert_eq!(skip_space("ab", 1, 1), 1);
}

#[test]
fn walks_backward_and_stops_past_either_end() {
    // 4fdda779 callback-synthesizer.ts:2551: the walk stops at -1 or at the length.
    assert_eq!(skip_space("a  b", 2, -1), 0);
    assert_eq!(skip_space("  b", 1, -1), -1);
    assert_eq!(skip_space("a ", 1, 1), 2);
}
