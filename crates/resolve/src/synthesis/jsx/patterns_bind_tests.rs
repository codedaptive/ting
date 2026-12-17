// codechi:test zut
use super::patterns_bind::patterns_bind;

#[test]
fn a_name_inside_a_pattern_binds() {
    // 4fdda779 callback-synthesizer.ts:2424-2431: the `{` at 6 closes at 10 in `const { A } = x;`.
    let code = "const { A } = x;";
    assert!(patterns_bind(code, &[(6, 10)], "A"));
    assert!(!patterns_bind(code, &[(6, 10)], "x"));
    assert!(!patterns_bind(code, &[], "A"));
}

#[test]
fn a_pattern_of_a_required_module_binds_nothing() {
    // 4fdda779 callback-synthesizer.ts:2420-2422: not in a declaration of `require(…)` or `import(…)`.
    assert!(!patterns_bind("const { B } = require('b');", &[(6, 10)], "B"));
}
