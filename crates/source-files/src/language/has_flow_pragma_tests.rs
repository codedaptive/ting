// codechi:test zut
use super::has_flow_pragma;

#[test]
fn finds_the_pragma_in_the_leading_comments() {
    assert!(has_flow_pragma("/**\n * @flow strict-local\n * @format\n */\nimport * as React from 'react';\n"));
    assert!(has_flow_pragma("// @flow\nconst a = 1;"));
    assert!(has_flow_pragma("#!/usr/bin/env node\n// @flow\nconst a = 1;"));
    assert!(has_flow_pragma("// header\n\n/* @flow */\n"));
}

#[test]
fn ignores_noflow_and_a_pragma_after_code() {
    assert!(!has_flow_pragma("// @noflow\nconst a = 1;"));
    assert!(!has_flow_pragma("// @flow\n// @noflow\n"));
    assert!(!has_flow_pragma("const a = 1;\n// @flow\n"));
    assert!(!has_flow_pragma("// @flowtype\n"));
    assert!(!has_flow_pragma("function plain() {}"));
}

#[test]
fn reads_only_the_first_4096_units() {
    let late = format!("/*{}*/\n// @flow\n", " ".repeat(5000));
    assert!(!has_flow_pragma(&late));
}

#[test]
fn skips_a_byte_order_mark_as_javascript_whitespace() {
    assert!(has_flow_pragma("\u{feff}// @flow\nconst a = 1;"));
}
