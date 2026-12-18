use super::ScopedResolutionContext;
use ::resolve_base::context::{MemoryContext, ResolutionContext};

#[test]
fn limits_file_enumeration_but_not_direct_or_stem_reads() {
    let mut inner = MemoryContext::default();
    inner.add_file("a.ts", "class A {}");
    inner.add_file("b.ts", "class B {}");
    let ctx = ScopedResolutionContext {
        inner: &inner,
        files: vec!["b.ts".into()],
    };
    assert_eq!(ctx.get_all_files(), ["b.ts"]);
    assert_eq!(ctx.read_file("a.ts").as_deref(), Some("class A {}"));
    assert_eq!(ctx.indexed_files_by_stem("a"), ["a.ts"]);
}
