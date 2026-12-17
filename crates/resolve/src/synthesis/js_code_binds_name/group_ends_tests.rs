// codechi:test zit
use super::group_end::group_end;
use super::group_ends::group_ends;

/// The table answers what `group_end` answers, at every offset and one past the end.
#[test]
fn group_ends_table_matches_group_end_everywhere() {
    let texts = [
        "",
        "{",
        "}",
        "a, b}, c",
        "{a}",
        "{a {b} c}",
        "{a {b {c} d} e}",
        "{a {b",
        "x} y] {[a]} [{b}] ]",
        "f(a = {x: [1, 2]}, b) {",
    ];
    for text in texts {
        let t = text.as_bytes();
        for (open, close) in [(b'{', b'}'), (b'[', b']')] {
            let table = group_ends(t, open, close);
            for p in 0..=t.len() + 1 {
                assert_eq!(
                    table.get(p).copied().flatten(),
                    group_end(t, p, open, close),
                    "{text:?} at {p}, {}",
                    char::from(open)
                );
            }
        }
    }
}
