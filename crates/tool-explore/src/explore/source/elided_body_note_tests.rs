// codechi:test zut
use super::*;
#[test]
fn body_note_is_an_exact_continuation_query() {
    assert_eq!(
        elided_body_note("a.rs", "f", 12, 40),
        "\n… lines 12-40 of `f` elided — explore `a.rs:12-40` returns them"
    );
}
