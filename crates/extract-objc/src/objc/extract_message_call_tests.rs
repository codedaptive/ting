// codechi:test rit
//! `extract_message_call` needs a walker context, so these run it through the walker (zit_).

mod integration {
    use super::super::test_support::{refs, run};
    use ::shared::{EdgeKind, ReferenceKind};

    const CALLS: ReferenceKind = ReferenceKind::Edge(EdgeKind::Calls);
    const REFERENCES: ReferenceKind = ReferenceKind::Edge(EdgeKind::References);

    fn method_refs(body: &str) -> Vec<(ReferenceKind, String, u32)> {
        let source = format!("@implementation W\n- (void)run {{\n{body}}}\n@end\n");
        let result = run("W.m", &source);
        refs(&result).into_iter().map(|(kind, name, line)| (kind, name.to_string(), line)).collect()
    }

    // tree-sitter.ts:6040-6063: an instance receiver qualifies the selector; self and super do not.
    #[test]
    fn zit_receivers_qualify_the_selector_except_self_and_super() {
        let refs = method_refs("  [rs next];\n  [self helper];\n  [super prepare:x];\n");
        assert_eq!(
            refs,
            [(CALLS, "rs.next".into(), 3), (CALLS, "helper".into(), 4), (CALLS, "prepare:".into(), 5)]
        );
    }

    // tree-sitter.ts:6046-6061: a capitalized receiver is a class, referenced at the receiver before the call.
    #[test]
    fn zit_a_class_receiver_is_also_referenced() {
        let refs = method_refs("  [SDImageCache sharedCache];\n");
        assert_eq!(refs, [(REFERENCES, "SDImageCache".into(), 3), (CALLS, "SDImageCache.sharedCache".into(), 3)]);
    }

    // tree-sitter.ts:6065-6088: a unary message to a class message is a factory chain; the inner message is its own call.
    #[test]
    fn zit_a_class_factory_chain_encodes_the_inner_selector() {
        let refs = method_refs("  [[Foo create] doIt];\n");
        assert!(refs.contains(&(CALLS, "Foo.create().doIt".into(), 3)), "{refs:?}");
        assert!(refs.contains(&(CALLS, "Foo.create".into(), 3)), "{refs:?}");
    }

    // tree-sitter.ts:6089-6093: an instance chain, or an outer selector with arguments, stays the bare selector.
    #[test]
    fn zit_other_chains_stay_bare() {
        let refs = method_refs("  [[obj foo] bar];\n  [[Foo create] setX:1];\n");
        assert!(refs.contains(&(CALLS, "bar".into(), 3)), "{refs:?}");
        assert!(refs.contains(&(CALLS, "setX:".into(), 4)), "{refs:?}");
    }

    // A plain C call is left to the default call extraction.
    #[test]
    fn zit_c_calls_keep_the_default_extraction() {
        assert_eq!(method_refs("  helper(1);\n"), [(CALLS, "helper".into(), 3)]);
    }
}
