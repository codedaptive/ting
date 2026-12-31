// codechi:test rit
use super::list_match_end::list_match_end;
use super::list_scan::ListScan;

/// 4fdda779 name-matcher.ts:13792-13796 with localBindingPatterns' `param` (:14062-14067): the match from one `(` ends
/// past the `{` or `=>` after the list, its return type read greedily; a control-flow head or a call matches nothing.
#[test]
fn zut_list_match_end_ends_where_the_regex_does() {
    let rows: [(&str, usize, Option<usize>); 7] = [
        ("function f(a, View) {", 10, Some(21)),
        ("if (View) {", 3, None),
        ("f(a, View);", 1, None),
        ("(View): { a } {", 0, Some(15)),
        ("(x = (a, b) => a, View) => 1", 0, Some(26)),
        ("(View, b) {", 0, Some(11)),
        ("(q, b} , View) {", 0, None),
    ];
    for (text, open, expected) in rows {
        assert_eq!(list_match_end(text, open, "View", &mut ListScan::default()), expected, "{text:?} at {open}");
    }
}

/// One scan shared by every `(` of a text gives each `(` the end a fresh scan gives it: where every walk keeps to its
/// own list and only the failed heads and group tables are shared, and where a later walk reaches heads an earlier
/// one walked.
#[test]
fn zut_list_match_end_shared_scan_ends_as_a_fresh_one() {
    let calls = "function g() { a.call(this, b), c.apply(this, d), e(this); }\n".repeat(3);
    let typed_this = format!("{calls}function f(this: Foo, x) {{");
    let rows: [(&str, &str); 5] = [
        (&calls, "this"),
        (&typed_this, "this"),
        ("f(g(a, b), function (b, name) {", "name"),
        (SHARED_HEADS, "name"),
        ("h(a, [b], name); k(c, {d}, name) => 1", "name"),
    ];
    for (text, name) in rows {
        let mut shared = ListScan::default();
        for (open, _) in text.match_indices('(') {
            assert_eq!(
                list_match_end(text, open, name, &mut shared),
                list_match_end(text, open, name, &mut ListScan::default()),
                "{text:?} at {open}"
            );
        }
    }
}

/// The `f(` walk steps over `g(` inside the type `<g(b, x: >`, records the head `z` (24) failed and matches from the
/// head `name` (18). The `g(` walk reaches `name` from `x: >` and, through it, the failed `z`.
const SHARED_HEADS: &str = "f(a: <g(b, x: > , name, z) {";

/// Hand-read ends over a shared scan: the later `(` still matches from the head `name` after the earlier walk recorded
/// the head past it failed, ending past the `{` (28) as the earlier one does.
#[test]
fn zut_list_match_end_shared_scan_hand_read() {
    let mut shared = ListScan::default();
    let ends: Vec<Option<usize>> = SHARED_HEADS
        .match_indices('(')
        .map(|(open, _)| list_match_end(SHARED_HEADS, open, "name", &mut shared))
        .collect();
    assert_eq!(ends, [Some(28), Some(28)]);
}
