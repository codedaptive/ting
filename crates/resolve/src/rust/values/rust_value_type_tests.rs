// codechi:test rit
//! Sibling unit tests of `rust_value_type`: only written evidence types a value: a literal macro, a struct literal, a
//! constructor call, a binding in scope, a reference, a `Box::new` (which records its wrapper), and an unwrap of a
//! `Result` or `Option` value. A path value is a binding (one segment), `None`, a unit variant's enum or the path itself; a
//! lowercase last segment or a SCREAMING_CASE constant has no type. A name nothing declares, and a value past the depth
//! bound, have no type. A literal, an array, a `vec!` or `format!` is typed only when it spans the whole
//! value (a closure only has to start it), and a parenthesized value only when its first `(` closes at the end: `(f)(a, b)` has no type.

use super::rust_value_type::rust_value_type;
use crate::rust::scope::rust_scopes_of;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

const SRC: &str = "pub struct Inner;\npub struct Thing { pub x: u8 }\nimpl Thing {\n    pub fn new() -> Thing {\n        Thing { x: 0 }\n    }\n}\npub fn lone() -> Option<Inner> {\n    None\n}\nfn f(x: Inner, _x: Thing, r: Result<Inner, Error>) {\n    let _last = 0;\n}\n";

/// The written type of `value` at the body's `let _last`, or `None`.
fn type_of(value: &str, depth: usize) -> Option<String> {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let scopes = rust_scopes_of("src/lib.rs", cx).expect("the file is read");
    let at = SRC.find("let _last").expect("the body is written");
    let r: UnresolvedRef = source_ref(
        SRC,
        "let _last",
        "x",
        "from",
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::References),
    );
    rust_value_type(value, at, &scopes, &r, cx, depth).map(|w| w.text)
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_vec_macro_is_a_vec_of_unknown_items() {
    assert_eq!(type_of("vec![1, 2]", 0).as_deref(), Some("Vec<_>"));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_format_macro_is_a_string() {
    assert_eq!(type_of("format!(\"a\")", 0).as_deref(), Some("String"));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_struct_literal_is_its_own_type() {
    assert_eq!(type_of("Thing { x: 0 }", 0).as_deref(), Some("Thing"));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn an_associated_constructor_returns_the_type_its_signature_writes() {
    assert_eq!(type_of("Thing::new()", 0).as_deref(), Some("Thing"));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_parameter_in_scope_is_its_declared_type() {
    assert_eq!(type_of("x", 0).as_deref(), Some("Inner"));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_reference_to_a_parameter_is_that_parameters_type() {
    assert_eq!(type_of("&x", 0).as_deref(), Some("Inner"));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_try_on_a_result_parameter_is_its_success_type() {
    assert_eq!(type_of("r?", 0).as_deref(), Some("Inner"));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_try_on_a_function_returning_an_option_is_its_payload() {
    assert_eq!(type_of("lone()?", 0).as_deref(), Some("Inner"));
}

/// Enhanced control (wrapper recorded): `Box::new(x)` is `x`'s type, held in a `Box` the lookup can see through.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_box_new_is_its_argument_type_held_in_a_box() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let scopes = rust_scopes_of("src/lib.rs", cx).expect("the file is read");
    let at = SRC.find("let _last").expect("the body is written");
    let r = source_ref(
        SRC,
        "let _last",
        "x",
        "from",
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::References),
    );
    let boxed = rust_value_type("Box::new(x)", at, &scopes, &r, cx, 0).expect("the boxed type");
    assert_eq!(boxed.text, "Inner");
    assert_eq!(boxed.wrappers, vec!["Box".to_string()]);
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_name_nothing_declares_has_no_type() {
    assert_eq!(type_of("nothing", 0), None);
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_value_past_the_depth_bound_has_no_type() {
    assert_eq!(type_of("x", 4), None);
}

fn unit_path_value(value: &str) -> Option<String> {
    let ctx = ::resolve_base::context::MemoryContext::default();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let scopes = crate::rust::scopes::RustScopes {
        code: String::new(),
        line_starts: vec![],
        fns: vec![],
        impls: vec![],
        close: Default::default(),
        events: vec![],
        open_after: vec![],
        bindings: Default::default(),
    };
    let r = UnresolvedRef {
        from_node_id: "f".into(),
        reference_name: "here".into(),
        reference_kind: ReferenceKind::Edge(EdgeKind::References),
        line: 1,
        column: 0,
        file_path: "src/lib.rs".into(),
        language: ::shared::Language::Rust,
        candidates: None,
        row_id: None,
        name_tail: None,
    };
    rust_value_type(value, 0, &scopes, &r, cx, 0).map(|w| w.text)
}

#[test]
fn zut_path_lowercase_last_segment_has_no_type() {
    assert_eq!(unit_path_value("foo::bar"), None);
}

#[test]
fn zut_path_screaming_last_segment_has_no_type() {
    assert_eq!(unit_path_value("Foo::ONE"), None);
}

#[test]
fn zut_path_bare_none_is_option() {
    assert_eq!(unit_path_value("None").as_deref(), Some("Option<_>"));
}

// Fork 4fdda779 name-matcher.ts:12070-12080, 12480-12489.
#[test]
fn zut_literal_residual_range_is_not_a_number() {
    assert_eq!(unit_path_value("1..=12"), None);
}

#[test]
fn zut_literal_residual_string_method_is_not_a_string_literal() {
    assert_ne!(unit_path_value("\"a\".to_string()").as_deref(), Some("()"));
}

#[test]
fn zut_string_literal_must_be_whole() {
    for value in ["\"a\"", "r#\"a\"#", "br\"a\""] {
        assert_eq!(unit_path_value(value).as_deref(), Some("()"), "{value}");
    }
    assert_ne!(unit_path_value("\"a\".to_string()").as_deref(), Some("()"));
}

#[test]
fn zut_char_and_byte_literals_must_be_whole() {
    for value in ["'a'", "b'a'"] {
        assert_eq!(unit_path_value(value).as_deref(), Some("()"), "{value}");
    }
    assert_ne!(unit_path_value("'a'.to_string()").as_deref(), Some("()"));
}

#[test]
fn zut_number_must_match_the_whole_literal() {
    assert_eq!(unit_path_value("-1").as_deref(), Some("()"));
    assert_eq!(unit_path_value("123_u32").as_deref(), Some("()"));
    assert_eq!(unit_path_value("1..=12"), None);
}

#[test]
fn zut_boolean_and_closure_values() {
    for value in ["true", "false", "|x| x", "move |x| x", "move   |x| x"] {
        assert_eq!(unit_path_value(value).as_deref(), Some("()"), "{value}");
    }
}

#[test]
fn zut_array_group_must_be_whole() {
    assert_eq!(unit_path_value("[1, 2]").as_deref(), Some("()"));
    assert_eq!(unit_path_value("[[1], [2]]").as_deref(), Some("()"));
    assert_ne!(unit_path_value("[1, 2].len()").as_deref(), Some("()"));
}

#[test]
fn zut_vec_and_format_macro_groups_must_be_whole() {
    for (value, expected) in [("vec![1]", "Vec<_>"), ("vec ! (1)", "Vec<_>"), ("format ! {\"x\"}", "String")] {
        assert_eq!(unit_path_value(value).as_deref(), Some(expected), "{value}");
    }
    assert_ne!(unit_path_value("vec![1].len()").as_deref(), Some("Vec<_>"));
    assert_ne!(unit_path_value("format!(\"x\").len()").as_deref(), Some("String"));
}

#[test]
fn zut_parentheses_must_enclose_the_entire_value() {
    assert_eq!(unit_path_value("(a, b)").as_deref(), Some("()"));
    assert_eq!(unit_path_value("(1,)").as_deref(), Some("()"));
    assert_eq!(unit_path_value("(1)").as_deref(), Some("()"));
    assert_eq!(unit_path_value("(f)(a, b)"), None);
}

mod integration {
    use super::*;
    use ::resolve_base::context::ResolutionContext;
    use ::resolve_base::types::ResolvedBy;

    const HASH_PROVIDER: &str = r#"
struct ContentHash;
impl ContentHash {
    fn bytes(&self) {}
}
struct Other;
impl Other {
    fn bytes(&self) {}
}
struct Store { hash_provider: fn(u8, u8) -> ContentHash }
impl Store {
    fn run(&self, x: u8) {
        let content_hash = (self.hash_provider)(x, x);
        content_hash.bytes();
    }
}
"#;

    const STRING_BYTES: &str = r#"
struct ContentHash;
impl ContentHash {
    fn as_bytes(&self) {}
}
struct Other;
impl Other {
    fn as_bytes(&self) {}
}
fn consume(_: &[u8]) {}
fn run() {
    let mut content = "x".to_string();
    consume(content.as_bytes());
}
"#;

    fn literal_receiver_match(source: &str, call: &str, name: &str) -> Option<(String, f64, ResolvedBy, bool)> {
        let ctx = rust_project(&[("Cargo.toml", "[package]\nname = \"app\"\n"), ("src/lib.rs", source)]);
        let caller = ctx.get_nodes_by_name("run").into_iter().next().expect("caller is extracted");
        let r = source_ref(source, call, name, &caller.id, "src/lib.rs", ReferenceKind::Edge(EdgeKind::Calls));
        let matched = crate::name_match::match_reference(
            &r,
            &ctx,
            &crate::swift::type_visibility::SwiftMemo::default(),
            &RustMemo::default(),
            &crate::name_match::ExactNameMemo::default(),
            &crate::driver::go::GoMemo::default(),
            &::resolve_base::import_resolver::JsImportResolver::new(),
        )?;
        let target = ctx.get_node_by_id(&matched.target_node_id)?;
        Some((target.qualified_name, matched.confidence, matched.resolved_by, matched.by_name))
    }

    // Fork 4fdda779 name-matcher.ts:12481-12485; unread values reach the receiver-word strategy.
    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_literal_receiver_hash_provider_reaches_receiver_word_pick() {
        assert_eq!(
            literal_receiver_match(HASH_PROVIDER, "content_hash.bytes()", "content_hash.bytes"),
            Some(("ContentHash::bytes".into(), 0.65, ResolvedBy::InstanceMethod, true)),
        );
    }

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_literal_receiver_string_method_reaches_receiver_word_pick() {
        assert_eq!(
            literal_receiver_match(STRING_BYTES, "content.as_bytes()", "content.as_bytes"),
            Some(("ContentHash::as_bytes".into(), 0.65, ResolvedBy::InstanceMethod, true)),
        );
    }

    #[test]
    #[ignore = "fork bug, fix after parity: a String's as_bytes is not a project method"]
    fn zit_literal_receiver_string_as_bytes_has_no_project_edge() {
        assert_eq!(literal_receiver_match(STRING_BYTES, "content.as_bytes()", "content.as_bytes"), None);
    }

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_single_parenthesized_value_keeps_its_type() {
        assert_eq!(type_of("(Thing { x: 0 })", 0).as_deref(), Some("Thing"));
    }

    // Fork 4fdda779 name-matcher.ts:12533-12542: path values distinguish bindings, constants, None and variants.
    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_path_local_binding_including_underscore_uses_declared_type() {
        assert_eq!(type_of("x", 0).as_deref(), Some("Inner"));
        assert_eq!(type_of("_x", 0).as_deref(), Some("Thing"));
    }

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_path_lowercase_last_segment_has_no_type() {
        for path in ["foo::bar", "m::helper", "Type::lower"] {
            assert_eq!(type_of(path, 0), None, "{path}");
        }
    }

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_path_multi_character_screaming_case_has_no_type() {
        for path in ["Foo::ONE", "MAX", "Scalar::ZERO", "m::X1"] {
            assert_eq!(type_of(path, 0), None, "{path}");
        }
    }

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_path_bare_none_is_option() {
        assert_eq!(type_of("None", 0).as_deref(), Some("Option<_>"));
    }

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_path_unit_variant_is_its_enum() {
        assert_eq!(type_of("Mode::Fast", 0).as_deref(), Some("Mode"));
        assert_eq!(type_of("m::Mode::Fast", 0).as_deref(), Some("m::Mode"));
    }

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_path_other_uppercase_path_is_itself() {
        assert_eq!(type_of("m::Thing", 0).as_deref(), Some("m::Thing"));
        assert_eq!(type_of("A", 0).as_deref(), Some("A"));
    }
}
