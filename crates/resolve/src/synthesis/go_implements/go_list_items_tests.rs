// codechi:test zut
//! Fork 4fdda779 callback-synthesizer.ts:914-956 (`goListItems`).

use super::go_list_items::go_list_items;

#[test]
fn zut_go_list_items() {
    // (text, open, items and closing offset); offsets counted by hand, in bytes.
    let rows: &[(&str, usize, Option<(&[&str], usize)>)] = &[
        ("(ctx context.Context, a, b int) (int, error)", 0, Some((&["ctx context.Context", "a", "b int"], 30))),
        ("()", 0, Some((&[], 1))),
        ("type C[K comparable, V any] struct", 6, Some((&["K comparable", "V any"], 26))),
        ("(f func(a, b int), m map[string]int)", 0, Some((&["f func(a, b int)", "m map[string]int"], 35))),
        ("(a int /* x, y */, b int)", 0, Some((&["a int", "b int"], 24))),
        ("(a int, // x, y\n b int)", 0, Some((&["a int", "b int"], 22))),
        ("(s struct{ T string `json:\"a,b\"` }, n int)", 0, Some((&["s struct{ T string `json:\"a,b\"` }", "n int"], 41))),
        ("(a, ')', b)", 0, Some((&["a", "')'", "b"], 10))),
        ("(\"a\\\",b\", c)", 0, Some((&["\"a\\\",b\"", "c"], 11))),
        ("(é int, ü string)", 0, Some((&["é int", "ü string"], 18))),
        ("(a, , b)", 0, Some((&["a", "b"], 7))),
        ("(a, b", 0, None),
        ("(a /* b)", 0, None),
        ("(a // b)", 0, None),
        ("(a, \"b)", 0, None),
    ];
    for (text, open, want) in rows {
        let want = want.map(|(items, end)| (items.iter().map(|s| s.to_string()).collect::<Vec<_>>(), end));
        assert_eq!(go_list_items(text, *open), want, "{text:?} at {open}");
    }
}
