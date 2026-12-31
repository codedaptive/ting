// codechi:test rit
use super::rust_typed_owner::rust_typed_owner;
use super::typed_owner::TypedOwner;
use crate::rust::modules::rust_ref_offset;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::rust_project;
use crate::test_support::RustCaller;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;

const CALLS: ReferenceKind = ReferenceKind::Edge(EdgeKind::Calls);
const REFERENCES: ReferenceKind = ReferenceKind::Edge(EdgeKind::References);
const IMPORTS: ReferenceKind = ReferenceKind::Edge(EdgeKind::Imports);

const CALLER: &str = concat!(
    "use crate::storage::Storage;\n",
    "fn typed() {\n",
    "    Storage::row_store();\n",
    "    Widget::new();\n",
    "    Self::new();\n",
    "    crate::storage::Storage::row_store();\n",
    "    crate::storage::take();\n",
    "}\n",
);

fn fixture() -> RustCaller {
    RustCaller {
        ctx: rust_project(&[
            ("Cargo.toml", "[package]\nname = \"app\"\n"),
            ("src/lib.rs", "pub mod storage; mod caller;\n"),
            ("src/storage.rs", "pub struct Storage;\nimpl Storage { pub fn row_store() {} }\npub fn take() {}\n"),
            ("src/caller.rs", CALLER),
        ]),
    }
}

/// `rust_typed_owner` for `name` written at `line` (column 4) of the caller, as `(typed, lone_type, the number of
/// project paths of the `use`s binding the owner)`; `None` when it refuses the path.
fn owner(p: &RustCaller, name: &str, kind: ReferenceKind, line: u32) -> Option<(bool, bool, Option<usize>)> {
    let mut r = uref("caller", name, kind, "src/caller.rs", Language::Rust, line);
    r.column = 4;
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &p.ctx, memo: &memo };
    let segs: Vec<String> = name.split("::").map(String::from).collect();
    let variants = kind == IMPORTS;
    rust_typed_owner(&segs, variants, rust_ref_offset(&r, cx), &r, cx)
        .map(|TypedOwner { typed, lone_type, owner_use }| (typed, lone_type, owner_use.map(|u| u.paths.len())))
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_path_through_a_type_outside_a_call_is_refused() {
    let p = fixture();
    assert_eq!(owner(&p, "crate::storage::Storage::row_store", REFERENCES, 6), None);
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_path_through_self_is_refused() {
    let p = fixture();
    // Three segments: no `use` lookup applies, so only the `Self` rule refuses it.
    assert_eq!(owner(&p, "crate::Self::new", CALLS, 5), None);
}
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_type_written_alone_that_no_use_binds_is_refused() {
    let p = fixture();
    assert_eq!(owner(&p, "Widget::new", CALLS, 4), None);
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_type_written_alone_that_a_use_binds_carries_that_use() {
    let p = fixture();
    assert_eq!(owner(&p, "Storage::row_store", CALLS, 3), Some((true, true, Some(1))));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_type_in_a_longer_call_path_is_typed_but_not_alone() {
    let p = fixture();
    assert_eq!(owner(&p, "crate::storage::Storage::row_store", CALLS, 6), Some((true, false, None)));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_path_through_a_module_is_not_typed() {
    let p = fixture();
    assert_eq!(owner(&p, "crate::storage::take", CALLS, 7), Some((false, false, None)));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_use_path_through_a_type_is_not_typed() {
    let p = fixture();
    assert_eq!(owner(&p, "crate::storage::Storage::row_store", IMPORTS, 1), Some((false, false, None)));
}
