// codechi:test rit
//! Sibling unit tests of `rust_read_type`: a written receiver type read to its kind, through references and the std deref
//! wrappers (`Box`, `Rc`, ...), which it records. A trait object reads as its traits (auto traits dropped), an unwritten type
//! or a declared generic with no bound evidence is unread, and a tuple is outside the project.

use crate::rust::types::rust_read_type;
use crate::rust::types::RustTypeKind;
use crate::rust::types::RustWrittenType;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::rust_project;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;

const SRC: &str = "pub struct Thing;\npub trait Show {}\n";

fn written(text: &str) -> RustWrittenType {
    RustWrittenType {
        text: text.into(),
        file: "src/lib.rs".into(),
        at: 0,
        ..Default::default()
    }
}

/// The read of `written` in `SRC`'s file, with the kind as text for the assertions.
fn read(written: &RustWrittenType) -> (RustTypeKind, Vec<String>, bool) {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let r = uref(
        "from",
        "get",
        ReferenceKind::Edge(EdgeKind::Calls),
        "src/lib.rs",
        Language::Rust,
        1,
    );
    let out = rust_read_type(written, &r, cx);
    (out.kind, out.wrappers, out.by_ref)
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_reference_is_read_through_and_recorded_as_by_reference() {
    let (kind, wrappers, by_ref) = read(&written("&mut Thing"));
    assert!(
        matches!(kind, RustTypeKind::Named { ref name, .. } if name == "Thing"),
        "{kind:?}"
    );
    assert!(wrappers.is_empty());
    assert!(by_ref);
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn std_wrappers_are_read_through_in_order_and_recorded() {
    let (kind, wrappers, _) = read(&written("Rc<Box<Thing>>"));
    assert!(
        matches!(kind, RustTypeKind::Named { ref name, .. } if name == "Thing"),
        "{kind:?}"
    );
    assert_eq!(wrappers, vec!["Rc".to_string(), "Box".to_string()]);
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_trait_object_reads_as_its_traits_without_auto_traits() {
    let (kind, _, _) = read(&written("dyn Show + Send"));
    assert!(
        matches!(kind, RustTypeKind::Traits(ref traits) if traits == &["Show".to_string()]),
        "{kind:?}"
    );
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn an_unwritten_type_is_unread() {
    let (kind, _, _) = read(&written("_"));
    assert!(matches!(kind, RustTypeKind::Unread), "{kind:?}");
}

/// Enhanced control (declared generic, no bounds): a generic the written type declares with no bounds reads as unread,
/// not as a named type `T` the project could look up (fork `rustReadType`: the empty bound list gives unread).
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_declared_generic_with_no_bound_evidence_is_unread() {
    let generic = RustWrittenType {
        text: "T".into(),
        generics: Some("T".into()),
        file: "src/lib.rs".into(),
        at: 0,
        ..Default::default()
    };
    let (kind, _, _) = read(&generic);
    assert!(matches!(kind, RustTypeKind::Unread), "{kind:?}");
}

/// Enhanced control (opaque parameter): a method's own generic that its call did not fix is opaque, so unread.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn an_opaque_parameter_is_unread() {
    let opaque = RustWrittenType {
        text: "T".into(),
        opaque: vec!["T".into()],
        file: "src/lib.rs".into(),
        at: 0,
        ..Default::default()
    };
    let (kind, _, _) = read(&opaque);
    assert!(matches!(kind, RustTypeKind::Unread), "{kind:?}");
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_tuple_is_outside_the_project() {
    let (kind, _, _) = read(&written("(u8, Thing)"));
    assert!(
        matches!(kind, RustTypeKind::Outside(ref s) if s == "("),
        "{kind:?}"
    );
}

/// Qualified wrapper: `crate::custom::Box` is the project's own path, not std's pointer, so the path stays
/// on the named type. The fork's `rustReadType` unwraps only a bare or std/alloc/core-prefixed wrapper.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_a_qualified_custom_box_stays_named_with_its_path() {
    let (kind, wrappers, _) = read(&written("crate::custom::Box<Item>"));
    let RustTypeKind::Named { name, path, args } = kind else {
        panic!("{kind:?}");
    };
    assert_eq!(name, "Box");
    assert_eq!(path, ["crate", "custom"]);
    assert_eq!(args, "Item");
    assert!(wrappers.is_empty(), "{wrappers:?}");
}

/// Bare-wrapper control: `Box<Item>` is read through and recorded by spelling, without resolving its declaration.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_a_bare_box_is_read_through_as_a_wrapper_control() {
    let (kind, wrappers, _) = read(&written("Box<Item>"));
    assert!(
        matches!(kind, RustTypeKind::Named { ref name, .. } if name == "Item"),
        "{kind:?}"
    );
    assert_eq!(wrappers, vec!["Box".to_string()]);
}

/// Control (std-prefixed wrapper): `std::boxed::Box<Item>` is the std pointer, read through, as the fork does.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_a_std_qualified_box_is_read_through_as_a_wrapper_control() {
    let (kind, wrappers, _) = read(&written("std::boxed::Box<Item>"));
    assert!(
        matches!(kind, RustTypeKind::Named { ref name, .. } if name == "Item"),
        "{kind:?}"
    );
    assert_eq!(wrappers, vec!["Box".to_string()]);
}

/// Bounded wrapper control (leading `::`): the typed reader accepts `::std::boxed::Box` as the std pointer and reads its
/// `Vec<Item>` through, as the fork's `rustReadType` (10670) does.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn bounded_wrapper_typed_a_leading_colon_std_box_keeps_its_wrapper_and_reads_its_vec() {
    let (kind, wrappers, _) = read(&written("::std::boxed::Box<Vec<Item>>"));
    let RustTypeKind::Named { name, path, args } = kind else {
        panic!("{kind:?}");
    };
    assert_eq!(name, "Vec");
    assert!(path.is_empty(), "{path:?}");
    assert_eq!(args, "Item");
    assert_eq!(wrappers, vec!["Box".to_string()]);
}

/// Bounded wrapper control (typed Pin): `Pin` is in the typed table, so `Pin<Vec<Item>>` is read through as the fork does.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn bounded_wrapper_typed_a_pin_is_read_through_control() {
    let (kind, wrappers, _) = read(&written("Pin<Vec<Item>>"));
    assert!(
        matches!(kind, RustTypeKind::Named { ref name, ref args, .. } if name == "Vec" && args == "Item"),
        "{kind:?}"
    );
    assert_eq!(wrappers, vec!["Pin".to_string()]);
}

/// Bounded wrapper control (typed ManuallyDrop): `ManuallyDrop` is in the typed table and is read through.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn bounded_wrapper_typed_a_manually_drop_is_read_through_control() {
    let (kind, wrappers, _) = read(&written("ManuallyDrop<Item>"));
    assert!(
        matches!(kind, RustTypeKind::Named { ref name, .. } if name == "Item"),
        "{kind:?}"
    );
    assert_eq!(wrappers, vec!["ManuallyDrop".to_string()]);
}

/// Bounded wrapper control (qualified Pin): `crate::custom::Pin` has a project root, so it is not the std pointer and stays
/// named, with its path and its arguments as written.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn bounded_wrapper_typed_a_crate_rooted_pin_stays_named_control() {
    let (kind, wrappers, _) = read(&written("crate::custom::Pin<Vec<Item>>"));
    let RustTypeKind::Named { name, path, args } = kind else {
        panic!("{kind:?}");
    };
    assert_eq!(name, "Pin");
    assert_eq!(path, ["crate", "custom"]);
    assert_eq!(args, "Vec<Item>");
    assert!(wrappers.is_empty(), "{wrappers:?}");
}

/// Bounded wrapper control (lifetime argument): `Ref<'a, Item>` drops its lifetime from the args and reads `Item`.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn bounded_wrapper_typed_a_ref_drops_its_lifetime_argument_control() {
    let (kind, wrappers, _) = read(&written("Ref<'a, Item>"));
    assert!(
        matches!(kind, RustTypeKind::Named { ref name, .. } if name == "Item"),
        "{kind:?}"
    );
    assert_eq!(wrappers, vec!["Ref".to_string()]);
}

/// Bounded wrapper control (vendor root): a dependency-rooted `Box` is not the std pointer and stays named.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn bounded_wrapper_typed_a_vendor_rooted_box_stays_named_control() {
    let (kind, wrappers, _) = read(&written("vendor::Box<Item>"));
    let RustTypeKind::Named { name, path, args } = kind else {
        panic!("{kind:?}");
    };
    assert_eq!(name, "Box");
    assert_eq!(path, ["vendor"]);
    assert_eq!(args, "Item");
    assert!(wrappers.is_empty(), "{wrappers:?}");
}
