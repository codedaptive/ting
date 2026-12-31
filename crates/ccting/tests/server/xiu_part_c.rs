// codechi:test rit
//! Xiu's file and inline commands agree with the registered MCP tools.
use crate::process_slot::process_slot;
use crate::xiu_fixture::fixture;
use crate::xiu_part_b::{answers, assert_completeness, complete, name_only, server};
use serde_json::json;

fn module_path(file: &str, expected: &str, missing: bool) {
    let _slot = process_slot(false);
    let fixture = fixture(true);
    let root = fixture.path.as_path();
    let server = server(root);
    let (value, text) = answers(
        &server,
        root,
        "module_path",
        json!({"file": file, "language": "rust"}),
        &["module-path", file, "rust"],
    );
    assert_completeness(&value, &text, None);
    assert_eq!(value["module_path"], expected);
    assert_eq!(value["crate"], "xiu_example");
    assert_eq!(value["parent"], "src/lib.rs");
    if missing {
        assert!(value["hash"].is_null());
    }
    assert_eq!(text.lines().next(), Some(file));
    assert!(
        text.lines()
            .any(|line| line == format!("module_path {expected}")),
        "{text}"
    );
}

#[test]
fn zit_imports_rust_use_statements() {
    let _slot = process_slot(false);
    let fixture = fixture(false);
    let root = fixture.path.as_path();
    let server = server(root);
    let (value, text) = answers(
        &server,
        root,
        "imports",
        json!({"file": "src/lib.rs"}),
        &["imports", "src/lib.rs"],
    );
    assert_completeness(&value, &text, None);
    let imports = value["imports"].as_array().unwrap();
    assert!(imports.contains(&json!({"line": 2, "text": "use crate::a::double;", "names": ["double"], "from": "crate::a"})), "{value}");
    assert!(imports.contains(&json!({"line": 3, "text": "use std::collections::{HashMap, HashSet};", "names": ["HashMap", "HashSet"], "from": "std::collections"})), "{value}");
    assert_eq!(text.lines().next(), Some("src/lib.rs"));
    assert!(
        text.lines()
            .any(|line| line == "3  use std::collections::{HashMap, HashSet};"),
        "{text}"
    );
}

fn inline_check(symbol: &str, inlinable: bool) {
    let _slot = process_slot(false);
    let fixture = fixture(false);
    let root = fixture.path.as_path();
    let server = server(root);
    let (value, text) = answers(
        &server,
        root,
        "inline_check",
        json!({"symbol": symbol}),
        &["inline-check", symbol],
    );
    assert_completeness(
        &value,
        &text,
        Some(if inlinable { name_only() } else { complete() }),
    );
    assert_eq!(value["inlinable"], inlinable);
    if inlinable {
        assert_eq!(value["id"], "src/a.rs::double");
        assert_eq!(value["body"], "x * 2");
        assert_eq!(value["params"], json!([{"name": "x", "text": "x: i32"}]));
        assert!(
            value["call_sites"]
                .as_array()
                .unwrap()
                .iter()
                .any(|site| site["file"] == "src/lib.rs"
                    && site["line"] == 4
                    && site["side_effects"] == false),
            "{value}"
        );
        assert_eq!(text.lines().next(), Some("src/a.rs::double"));
        assert_eq!(text.lines().nth(1), Some("inlinable"));
        assert_eq!(text.lines().nth(2), Some("body: x * 2"));
    } else {
        assert_eq!(value["reason"], "defer");
        assert_eq!(text.lines().next(), Some("src/lib.rs::bound"));
        assert_eq!(text.lines().nth(1), Some("not inlinable: defer"));
    }
}

macro_rules! rows {
    ($runner:ident; $($name:ident: ($($arg:expr),+)),+ $(,)?) => {
        $(#[test] fn $name() { $runner($($arg),+); })+
    };
}
rows!(module_path; zit_module_path_existing: ("src/a.rs", "crate::a", false), zit_module_path_future: ("src/b.rs", "crate::b", true));
rows!(inline_check; zit_inline_check_expression: ("double", true), zit_inline_check_let: ("bound", false));
