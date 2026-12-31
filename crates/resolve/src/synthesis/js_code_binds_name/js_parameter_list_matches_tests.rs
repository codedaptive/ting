// codechi:test zut
use super::js_parameter_list_matches::js_parameter_list_matches;

/// 4fdda779 name-matcher.ts:13792-13796 under `matchAll`: leftmost matches that never overlap; a list inside an
/// earlier match's default (`(View) => 1` at 5) is not a match of its own.
#[test]
fn zut_js_parameter_list_matches_lists_each_match() {
    let rows: [(&str, Vec<(usize, usize)>); 4] = [
        ("(View) => (View) => View", vec![(0, 9), (10, 19)]),
        ("(a = (View) => 1, View) {", vec![(0, 25)]),
        ("f(View); g = (View) => 1", vec![(13, 22)]),
        ("while (View) {", vec![]),
    ];
    for (code, expected) in rows {
        assert_eq!(js_parameter_list_matches(code, "View"), expected, "{code:?}");
    }
}
