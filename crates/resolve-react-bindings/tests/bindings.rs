use shared_model::fixtures::node;
use resolve_context_memory::MemoryContext;
use resolve_react_bindings::*;
use shared_model::{Language, NodeKind};

#[test]
fn script_names_and_patterns() {
    for (file, lang) in [
        ("a.ts", Language::Typescript), ("a.mts", Language::Typescript), ("a.cts", Language::Typescript),
        ("a.tsx", Language::Tsx), ("a.jsx", Language::Jsx), ("other", Language::Javascript),
    ] {
        assert_eq!(script_language(file), lang);
    }
    for (name, len) in [("", 0), ("9X", 0), ("$abc_.", 5), ("_2é", 2)] {
        assert_eq!(identifier_len(name), len);
    }
    assert!(is_pascal_case("Box2"));
    for bad in ["", "x", "_X", "X_1", "À"] {
        assert!(!is_pascal_case(bad));
    }
    let pattern = js_regex(r"^\s\w+\b$").unwrap();
    assert!(pattern.is_match("\u{feff}a_2"));
    assert!(!pattern.is_match("\u{85}a"));
    assert!(!pattern.is_match(" é"));
    assert!(js_regex("[").is_err());
}

#[test]
fn nested_items_and_properties() {
    assert_eq!(top_level_items(", f(a,b), 'a,b',"), ["", "f(a,b)", "'a,b'"]);
    assert_eq!(top_level_items("a, 'b,c"), ["a", "'b,c"]);
    assert!(top_level_items("").is_empty());
    assert_eq!(binding_property("'default': Page = F"), Some(("default", "Page")));
    assert_eq!(binding_property("Page"), Some(("Page", "Page")));
    assert_eq!(binding_property("Page:"), Some(("Page", "")));
    for bad in ["", "1", "'a", "a => b", "a == b"] {
        assert_eq!(binding_property(bad), None);
    }
    let entries = object_entries("x, a: first, ...rest, 'a': second, m() {}, ...more, 3");
    assert_eq!(entries.props["x"], "x");
    assert_eq!(entries.props["a"], "second");
    assert_eq!(entries.props["m"], "function () {}");
    assert_eq!(entries.props.len(), 3);
    assert_eq!(entries.spreads, ["rest", "more"]);
}

#[test]
fn expression_boundaries() {
    assert_eq!(initializer_at("x: T = a", 1), Some(6));
    for bad in ["x;", "x => y", "x == y", "x('", "x,", "x)"] {
        assert_eq!(initializer_at(bad, 1), None);
    }
    assert_eq!(statement_end("f(a,b), z", 0, true), 6);
    assert_eq!(statement_end("x, y;", 0, false), 4);
    assert_eq!(statement_end("x +\ny\nz", 0, false), 5);
    assert_eq!(statement_end("f('", 0, false), 3);
    let arrow = function_parts(" async (x): T => x ").unwrap();
    assert_eq!((arrow.params, arrow.body, arrow.block), ("x", "x", false));
    let block = function_parts("function f(x,y) {return x}").unwrap();
    assert_eq!((block.params, block.body, block.block), ("x,y", "return x", true));
    for bad in ["const x", "(x", "x => {", "x => {} extra"] {
        assert!(function_parts(bad).is_none(), "{bad}");
    }
}

#[test]
fn declarations_use_utf16_columns() {
    let mut ctx = MemoryContext::default();
    let mut value = node("v", NodeKind::Constant, "A", "A", "a.ts", Language::Typescript, 1);
    assert_eq!(declaration_text(&value, &ctx), "");
    assert_eq!(held_binding(&value, &ctx), None);
    ctx.add_file("a.ts", "😀A = Page as FC; more");
    value.start_column = 2;
    value.end_line = 1;
    value.end_column = 16;
    assert_eq!(declaration_text(&value, &ctx), "A = Page as FC");
    assert_eq!(held_binding(&value, &ctx).as_deref(), Some("Page"));
    value.name = "Page".into();
    value.start_column = 0;
    value.end_column = 0;
    let mut other = MemoryContext::default();
    other.add_file("a.ts", "Page = Page");
    assert_eq!(held_binding(&value, &other), None);
}
