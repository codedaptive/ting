// codechi:test zut
use super::js_parameter_binds::js_parameter_binds;

/// Fork name-matcher.ts:14024-14067: from the `(` at 0, whether the list declares `x` and opens a body or an arrow.
/// Earlier parameters may carry types and defaults holding commas and arrows; a modifier word may itself be a
/// parameter's name; a spread, a call's argument list or a non-parameter token before `x` binds nothing.
#[test]
fn zut_js_parameter_binds_reads_one_list() {
    let rows: [(&str, bool); 11] = [
        ("(x) => 1", true),
        ("(x?: number): void {", true),
        ("(cb: () => void, x) => 1", true),
        ("(a = (p, q) => p - q, x = 2) => 1", true),
        ("({ a, b }: { a: A, b: B }, [c, d], x) {", true),
        ("(private = 3, x) => 1", true),
        ("(ok = f.length > 0, x) => 1", true),
        // The fork's behaviour: its param pattern allows `...` only before the parameters ahead of the name
        // (name-matcher.ts:14063) and none before the name itself (:14065), so a rest parameter named like the
        // reference is not a binding.
        ("(...x) => 1", false),
        ("(x)", false),
        ("('a', x) => 1", false),
        ("(xy) => 1", false),
    ];
    for (source, expected) in rows {
        assert_eq!(js_parameter_binds(source, 0, "x"), expected, "{source}");
    }
}
