//! Recorded unresolved supertype names read back through the trait.

use resolve_context_memory::MemoryContext;
use resolve_base_model::context::ResolutionContext;

#[test]
fn zut_record_unresolved_supertype_changes_generation_on_each_call() {
    let ctx = MemoryContext::default();
    let before = ctx.supertype_generation();
    ctx.record_unresolved_supertype("A", "Missing");
    let after = ctx.supertype_generation();
    assert_ne!(after, before);
    assert_eq!(ctx.supertype_generation(), after);
    ctx.record_unresolved_supertype("A", "Missing");
    assert_ne!(ctx.supertype_generation(), after);
}

#[test]
fn unresolved_names_are_sorted_per_node() {
    let ctx = MemoryContext::default();
    ctx.record_unresolved_supertype("A", "View");
    ctx.record_unresolved_supertype("A", "Codable");
    ctx.record_unresolved_supertype("B", "Error");
    assert_eq!(ctx.get_unresolved_supertype_names("A"), ["Codable", "View"]);
    assert_eq!(ctx.get_unresolved_supertype_names("B"), ["Error"]);
    assert!(ctx.get_unresolved_supertype_names("C").is_empty());
}
