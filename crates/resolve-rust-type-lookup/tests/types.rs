use resolve_base_model::context::MemoryContext;
use resolve_language_fake::call;
use resolve_rust_context::RustCx;
use resolve_rust_type_lookup::*;
use resolve_scope_data::RustMemo;
use shared_model::Language;

#[test]
fn outside_types_are_distinct_from_missing_project_types() {
    let ctx = MemoryContext::default();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let r = call("x.run", Language::Rust);
    for (name, outside) in [("Vec", true), ("u8", true), ("Unknown", false)] {
        assert_eq!(rust_is_std_type(name), outside);
        assert_eq!(rust_type_lookup(name, &[], "file", 0, &r, cx), (vec![], outside, !outside, name.into()));
    }
    assert!(rust_std_methods("Box", "new", false));
    assert!(rust_std_methods("Box", "deref", true));
    assert!(!rust_std_methods("Other", "new", false));
    assert_eq!(rust_type_text_at(" Option<(A, B)>, y"), "Option<(A, B)>");
    assert_eq!(rust_type_text_at(""), "");
}
