// codechi:test zut
use super::split_vb_args;

// Fork vbnet-receivers.ts:124-141.
#[test]
fn zut_split_vb_args_splits_top_level_items() {
    let rows: [(&str, usize, Option<&[&str]>); 5] = [
        ("f(a, b(c, d), {e, f})", 1, Some(&["a", "b(c, d)", "{e, f}"])),
        ("( x ,y )", 0, Some(&["x", "y"])),
        ("()", 0, Some(&[""])),
        ("(a, )", 0, Some(&["a", ""])),
        ("(a", 0, None),
    ];
    for (text, open, want) in rows {
        let want = want.map(|w| w.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(split_vb_args(text, open), want, "{text}");
    }
}
