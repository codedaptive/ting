use super::ReferenceResolver;
use ::resolve_base::context::MemoryContext;

#[test]
fn borrows_the_resolvers_memo() {
    let ctx = MemoryContext::default();
    let resolver = ReferenceResolver::new(&ctx);
    assert!(std::ptr::eq(resolver.rust_memo(), &resolver.rust));
}
