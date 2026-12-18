// codechi:test rit
use super::rust_field_declaration;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn macro_fields_keep_their_own_pin_metadata() {
    let source = "pin_project! {\n pub struct Timeout<W> {\n #[pin]\n inner:W,\n timer: Option<Sleep>,\n }\n}\nfn run() { here(); }\n";
    let ctx = rust_project(&[("src/lib.rs", source)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let r = source_ref(
        source,
        "here()",
        "here",
        "run",
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    assert_eq!(
        rust_field_declaration("Timeout", "inner", &r, cx),
        Some(("W".into(), true))
    );
    assert_eq!(
        rust_field_declaration("Timeout", "timer", &r, cx),
        Some(("Option<Sleep>".into(), false))
    );
    assert!(rust_field_declaration("Timeout", "missing", &r, cx).is_none());
}
