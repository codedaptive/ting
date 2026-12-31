// codechi:test zut
use super::binds_pattern::binds_pattern;

#[test]
fn declaration_and_parameter_patterns_bind() {
    // 4fdda779 callback-synthesizer.ts:2462-2491.
    assert!(binds_pattern("const { A } = x", 6, 0));
    assert!(binds_pattern("let [A] = y", 4, 0));
    assert!(binds_pattern("f({ A }) {", 2, 0));
}

#[test]
fn imports_values_and_control_heads_do_not() {
    // 4fdda779 callback-synthesizer.ts:2371, 2489-2490, 2499.
    assert!(!binds_pattern("const { A } = require('a')", 6, 0));
    assert!(!binds_pattern("x = { A }", 4, 0));
    assert!(!binds_pattern("if ({ A }) {", 4, 0));
}

#[test]
fn nesting_stops_past_eight_levels() {
    // 4fdda779 callback-synthesizer.ts:2468: `if (depth > 8) return false`.
    assert!(binds_pattern("const { A } = x", 6, 8));
    assert!(!binds_pattern("const { A } = x", 6, 9));
}
