// codechi:test zut
use super::js_parameter_parts::js_parameter_parts;

/// Fork name-matcher.ts:14024-14036: a type or default runs to the `,` or `)` that ends it, over balanced groups, type
/// arguments holding commas and arrows, and `<`/`>` spaced as operators; an unclosed `<` ends it.
#[test]
fn zut_js_parameter_parts_runs_to_the_end() {
    let rows: [(&str, usize, usize, Option<usize>); 9] = [
        (": Map<K, V>, x", 1, 1, Some(11)),
        ("(a: number) => void, y", 0, 1, Some(19)),
        ("F<() => T>, y", 0, 1, Some(10)),
        ("f.length > 0)", 0, 1, Some(12)),
        ("a < b)", 0, 1, Some(5)),
        ("x => y)", 0, 1, Some(6)),
        ("a<b, c", 0, 1, Some(1)),
        (")", 0, 0, Some(0)),
        (")", 0, 1, None),
    ];
    for (source, at, min, expected) in rows {
        assert_eq!(js_parameter_parts(source, at, min), expected, "{source}");
    }
}
