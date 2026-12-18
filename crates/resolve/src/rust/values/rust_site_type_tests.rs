// codechi:test rit
//! Sibling unit tests of `rust_site_type`: a pattern name takes the type its pattern site declares. `Some` and `Ok` read the
//! first argument of an `Option` or `Result`, `Err` the second of a `Result`, a tuple position its element, a struct field
//! the declared field. An enum variant needs an enum owner, and a field the struct does not declare has no type. `Self::Variant` reads
//! through the impl's enum, a variant's owner must be an enum even when a struct shares its name, and a one-segment
//! pattern naming an enum has no type.

use super::rust_site_type::rust_site_type;
use crate::rust::scope::rust_scopes_of;
use crate::rust::scopes::RustPatternSite;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

const SRC: &str = "pub struct Inner;\npub struct Thing { pub x: u8 }\npub struct Other;\npub enum Mode { Fast }\nfn f(o: Option<Inner>, r: Result<Inner, Error>, t: (u8, Inner), th: Thing, m: Mode) {\n    let _a = o;\n}\n";

fn site(path: &str, index: Option<usize>, field: Option<&str>) -> RustPatternSite {
    RustPatternSite {
        path: path.into(),
        index,
        field: field.map(String::from),
    }
}

/// The written type `site` declares, with `scrutinee` the bound value's name.
fn declared_by(pattern: &RustPatternSite, scrutinee: Option<&str>) -> Option<String> {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let scopes = rust_scopes_of("src/lib.rs", cx).expect("the file is read");
    let r: UnresolvedRef = source_ref(
        SRC,
        "let _a",
        "o",
        "from",
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::References),
    );
    let at = SRC.find("let _a").expect("the site is written");
    rust_site_type(pattern, scrutinee, at, &scopes, &r, cx, 0).map(|w| w.text)
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_some_pattern_is_the_option_payload() {
    assert_eq!(
        declared_by(&site("Some", Some(0), None), Some("o")).as_deref(),
        Some("Inner")
    );
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn an_err_pattern_is_the_result_error_type() {
    assert_eq!(
        declared_by(&site("Err", Some(0), None), Some("r")).as_deref(),
        Some("Error")
    );
}

/// Enhanced control: `Err` names the second argument of a `Result`, so on an `Option` it has no type.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn an_err_pattern_on_an_option_has_no_type() {
    assert_eq!(declared_by(&site("Err", Some(0), None), Some("o")), None);
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_tuple_position_is_the_tuple_element() {
    assert_eq!(
        declared_by(&site("", Some(1), None), Some("t")).as_deref(),
        Some("Inner")
    );
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_struct_field_is_the_declared_field_type() {
    assert_eq!(
        declared_by(&site("Thing", None, Some("x")), Some("th")).as_deref(),
        Some("u8")
    );
}

/// Enhanced control (variant namesake): `Thing::Fast` names a variant only of an enum, and `Thing` is a struct.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_variant_path_on_a_struct_is_no_type() {
    assert_eq!(
        declared_by(&site("Thing::Fast", None, Some("x")), Some("th")),
        None
    );
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_field_the_struct_does_not_declare_has_no_type() {
    assert_eq!(
        declared_by(&site("Thing", None, Some("missing")), Some("th")),
        None
    );
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_tuple_position_with_no_scrutinee_has_no_type() {
    assert_eq!(declared_by(&site("", Some(1), None), None), None);
}

// Fork rustPatternDeclaration, name-matcher.ts:12998-13018.
const PATTERN_SOURCE: &str = "pub enum E {\n    Pair(Box<E>, Box<E>),\n    Leaf,\n}\nimpl E {\n    pub fn ev(&self) -> u8 {\n        match self { Self::Pair(l, r) => l.ev() + r.ev(), Self::Leaf => 0 }\n    }\n}\n";

fn pattern_node(name: &str, qualified_name: &str, kind: ::shared::NodeKind, line: u32) -> ::shared::Node {
    ::shared::Node {
        id: qualified_name.into(),
        kind,
        name: name.into(),
        qualified_name: qualified_name.into(),
        file_path: "src/lib.rs".into(),
        language: ::shared::Language::Rust,
        start_line: line,
        end_line: line,
        start_column: 0,
        end_column: 0,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: None,
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: 0,
    }
}

fn pattern_written_type(path: &str, struct_namesake: bool) -> Option<String> {
    let mut ctx = ::resolve_base::context::MemoryContext::default();
    ctx.add_file("src/lib.rs", PATTERN_SOURCE);
    ctx.add_node(pattern_node("E", "E", ::shared::NodeKind::Enum, 1));
    ctx.add_node(pattern_node("Pair", "E::Pair", ::shared::NodeKind::EnumMember, 2));
    if struct_namesake {
        ctx.add_node(pattern_node("E", "other::E", ::shared::NodeKind::Struct, 1));
    }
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
        from_node_id: "ev".into(),
        reference_name: "ev".into(),
        reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
        line: 7,
        column: 0,
        file_path: "src/lib.rs".into(),
        language: ::shared::Language::Rust,
        candidates: None,
        row_id: None,
        name_tail: None,
    };
    let at = PATTERN_SOURCE.find("Self::Pair").unwrap();
    rust_site_type(&site(path, Some(0), None), None, at, &scopes, &r, cx, 0)
        .map(|written| written.text)
}

#[test]
fn zut_pattern_self_variant_first_field_has_its_declared_type() {
    assert_eq!(pattern_written_type("Self::Pair", false).as_deref(), Some("Box<E>"));
}

#[test]
fn zut_pattern_named_enum_variant_keeps_its_declared_type() {
    assert_eq!(pattern_written_type("E::Pair", false).as_deref(), Some("Box<E>"));
}

#[test]
fn zut_pattern_variant_ignores_a_struct_namesake_before_uniqueness() {
    assert_eq!(pattern_written_type("E::Pair", true).as_deref(), Some("Box<E>"));
}

#[test]
fn zut_pattern_one_segment_enum_has_no_pattern_field_type() {
    assert_eq!(pattern_written_type("E", false), None);
}

mod integration {
    use super::*;

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_pattern_self_variant_bindings_resolve_both_method_calls() {
        use crate::rust::receivers::match_rust_typed_receiver_call;
        use crate::rust::types::RustCallResult;
        use ::resolve_base::test_support::declared;
        use ::resolve_base::types::ResolvedBy;

        let ctx = rust_project(&[("src/lib.rs", PATTERN_SOURCE)]);
        let memo = RustMemo::default();
        let cx = RustCx { ctx: &ctx, memo: &memo };
        let method = declared(&ctx, "src/lib.rs", "ev");
        assert_eq!(method.qualified_name, "E::ev");
        let answers: Vec<_> = [("l", "l.ev()"), ("r", "r.ev()")]
            .into_iter()
            .map(|(receiver, text)| {
                let r = source_ref(
                    PATTERN_SOURCE,
                    text,
                    "ev",
                    &method.id,
                    "src/lib.rs",
                    ReferenceKind::Edge(EdgeKind::Calls),
                );
                match match_rust_typed_receiver_call(receiver, "ev", &r, cx) {
                    RustCallResult::Answer(Some(found)) => {
                        Some((found.target_node_id, found.confidence, found.resolved_by))
                    }
                    _ => None,
                }
            })
            .collect();
        assert_eq!(
            answers,
            vec![
                Some((method.id.clone(), 0.9, ResolvedBy::InstanceMethod)),
                Some((method.id, 0.9, ResolvedBy::InstanceMethod)),
            ]
        );
    }

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_pattern_self_variant_uses_enclosing_impl_enum() {
        let ctx = rust_project(&[("src/lib.rs", PATTERN_SOURCE)]);
        let memo = RustMemo::default();
        let cx = RustCx { ctx: &ctx, memo: &memo };
        let scopes = rust_scopes_of("src/lib.rs", cx).unwrap();
        let r = source_ref(
            PATTERN_SOURCE,
            "Self::Pair",
            "ev",
            "from",
            "src/lib.rs",
            ReferenceKind::Edge(EdgeKind::Calls),
        );
        let at = PATTERN_SOURCE.find("Self::Pair").unwrap();
        assert_eq!(
            rust_site_type(&site("Self::Pair", Some(0), None), None, at, &scopes, &r, cx, 0)
                .map(|written| written.text)
                .as_deref(),
            Some("Box<E>")
        );
    }
}
