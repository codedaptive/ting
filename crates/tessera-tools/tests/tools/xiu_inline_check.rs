use ::tool_orphans::handlers::inline_check::answer_inline_check;
use serde_json::{json, Value};

use crate::indexed_repo::IndexedRepo;
use crate::xiu_b_fixture::answer;

const FILES: &[(&str, &str)] = &[
    ("src/lib.rs", "pub mod def;\npub mod caller;\n"),
    ("src/def.rs", "pub fn add(a: i32, b: i32) -> i32 { a + b }\npub struct Thing;\n"),
    ("src/caller.rs", "use crate::def::add;\npub fn caller() { add(1, 2); }\npub fn value() { let f = add; let _ = [1].map(add); }\n"),
    ("dirty.rs", "fn g() -> i32 { 1 }\nfn dirty(a: i32, b: i32) -> i32 { a + b }\nfn caller() { dirty(g(), 1); }\n"),
    ("defer.rs", "fn g() -> i32 { 1 }\nasync fn deferred(a: i32) -> i32 { a }\nfn caller() { deferred(g()); }\n"),
    ("let.rs", "fn g() -> i32 { 1 }\nfn bound(a: i32) -> i32 { let x = a; x }\nfn caller() { bound(g()); }\n"),
    ("multi.rs", "fn g() -> i32 { 1 }\nfn clean(a: i32) -> i32 { a; a }\nfn dirty_multi(a: i32) -> i32 { a; a }\nfn caller() { clean(1); dirty_multi(g()); }\n"),
    ("inline.py", "def pyadd(a, b=2):\n    return a + b\ndef caller():\n    return pyadd(1)\ndef two(a):\n    b = a\n    return b\n"),
    ("other.js", "export function foreign() { return 1; }\n"),
    ("body_less.rs", "pub trait Shape {\n    fn area(&self) -> f64;\n}\n"),
    ("body_less_called.rs", "pub trait Drawable {\n    fn draw(&self);\n}\npub fn caller(value: &impl Drawable) { value.draw(); }\n"),
];

fn repo() -> IndexedRepo { IndexedRepo::new("xiu-inline", FILES) }

fn check(id: &str, expected: Value) {
    let repo = repo();
    let result = answer(&repo, answer_inline_check, json!({"symbol":id, "format":"json"}));
    assert_eq!(result["id"], id, "{result}");
    for (key, value) in expected.as_object().unwrap() {
        assert_eq!(&result[key], value, "{result}");
    }
    if let Some(sites) = expected.get("call_sites").and_then(Value::as_array) {
        for (site, expected_site) in result["call_sites"].as_array().unwrap().iter().zip(sites) {
            assert!(site.as_object().unwrap().keys().eq(expected_site.as_object().unwrap().keys()), "{site}");
        }
    }
    assert!(result["files"].is_array());
    assert!(result["completeness"].is_object());
    assert!(result["indexState"].is_array());
    if result["inlinable"] == false {
        assert!(result.get("body").is_none());
        assert!(result.get("params").is_none());
    }
}

fn zit_xiu_inline_check_non_function() {
    let repo = repo();
    let result = answer(&repo, answer_inline_check, json!({"symbol":"src/def.rs::Thing"}));
    assert_eq!(result["unsupported"], "Thing is a struct, not a function or method.", "{result}");
    assert_eq!(result["id"], "src/def.rs::Thing", "{result}");
    assert!(result.get("inlinable").is_none());
}

fn zit_xiu_inline_check_unsupported_language() {
    let repo = repo();
    let result = answer(&repo, answer_inline_check, json!({"symbol":"other.js::foreign"}));
    assert!(result.get("id").is_none(), "{result}");
    assert_eq!(result["unsupported"], "not supported for javascript yet", "{result}");
    assert!(result["indexState"].is_array(), "{result}");
    assert!(result.get("inlinable").is_none(), "{result}");
}

fn zit_xiu_inline_check_stale_call_site() {
    let repo = repo();
    std::fs::write(repo.root().join("src/caller.rs"), "use crate::def::add;\n// moved\npub fn caller() { add(1, 2); }\n").unwrap();
    let result = answer(&repo, answer_inline_check, json!({"symbol":"src/def.rs::add"}));
    assert!(result["call_sites"].as_array().unwrap().iter().all(|site| site["file"] != "src/caller.rs"));
    let file = result["files"].as_array().unwrap().iter().find(|file| file["file"] == "src/caller.rs").unwrap();
    assert_eq!(file["stale"], true);
    assert_eq!(result["completeness"]["complete"], false);
    assert!(result["completeness"]["reasons"].as_array().unwrap().iter().any(|r| r["kind"] == "stale"));
    assert!(result["indexState"].is_array());
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    rows!(cases, check;
        // The index binds caller.rs's call to add by exact-match across files: name-only (rule 50), so unverified (rule 59).
        zit_xiu_inline_check_rust: ("src/def.rs::add", json!({
            "inlinable":true, "body":"a + b", "params":[{"name":"a","text":"a: i32"},{"name":"b","text":"b: i32"}],
            "call_sites":[{"file":"src/caller.rs","line":2,"col":18,"end_col":21,"kind":"use","verified":false,"side_effects":false}]
        })),
        zit_xiu_inline_check_python: ("inline.py::pyadd", json!({
            "inlinable":true, "body":"a + b", "params":[{"name":"a","text":"a"},{"name":"b","text":"b=2"}],
            "call_sites":[{"file":"inline.py","line":4,"col":11,"end_col":16,"kind":"use","verified":true,"side_effects":false}]
        })),
        zit_xiu_inline_check_python_false: ("inline.py::two", json!({"inlinable":false,"reason":"not-single-statement","call_sites":[]})),
        zit_xiu_inline_check_side_effect: ("dirty.rs::dirty", json!({
            "inlinable":false,"reason":"side-effect-arg",
            "call_sites":[{"file":"dirty.rs","line":3,"col":14,"end_col":19,"kind":"use","verified":true,"side_effects":true}]
        })),
        zit_xiu_inline_check_async_precedes_side_effect: ("defer.rs::deferred", json!({"inlinable":false,"reason":"defer"})),
        zit_xiu_inline_check_let_precedes_side_effect: ("let.rs::bound", json!({"inlinable":false,"reason":"defer"})),
        zit_xiu_inline_check_two_statements_clean: ("multi.rs::clean", json!({"inlinable":false,"reason":"not-single-statement"})),
        zit_xiu_inline_check_side_effect_precedes_two_statements: ("multi.rs::dirty_multi", json!({"inlinable":false,"reason":"side-effect-arg"})),
        zit_xiu_inline_check_body_less_method: ("body_less.rs::Shape::area", json!({"inlinable":false,"reason":"not-single-statement","call_sites":[]})),
        zit_xiu_inline_check_body_less_method_called: ("body_less_called.rs::Drawable::draw", json!({
            "inlinable":false,"reason":"not-single-statement",
            "call_sites":[{"file":"body_less_called.rs","line":4,"col":45,"end_col":49,"kind":"use","verified":true,"side_effects":false}]
        })),
    );
    scenarios!(cases;
        zit_xiu_inline_check_non_function,
        zit_xiu_inline_check_unsupported_language,
        zit_xiu_inline_check_stale_call_site,
    );
}
