// codechi:test rit
mod integration {
    use super::super::es5_prototype_method::es5_prototype_method;
    use ::resolve_base::context::MemoryContext;
    use ::resolve_base::test_support::{node, uref};
    use ::resolve_base::types::{ResolvedBy, UnresolvedRef};
    use ::shared::{EdgeKind, Language, NodeKind};

    fn fixture(source: &str, ctor_language: Language) -> (MemoryContext, UnresolvedRef) {
        let mut ctx = MemoryContext::default();
        ctx.add_file("src/params.js", source);
        ctx.add_node(node("ctor", NodeKind::Function, "Params", "Params", "src/params.js", ctor_language, 1));
        ctx.add_node(node("render", NodeKind::Function, "render", "render", "src/params.js", Language::Javascript, 2));
        let r = uref("caller", "new Params().render", EdgeKind::Calls.into(), "src/app.js", Language::Javascript, 1);
        (ctx, r)
    }

    // Fork name-matcher.ts:31211-31220: a unique prototype function resolves as an instance method.
    #[test]
    fn zit_es5_prototype_method_unique() {
        let (ctx, r) = fixture("function Params() {}\nParams.prototype.render = function render() {};\n", Language::Javascript);
        let found = es5_prototype_method("Params", "render", &r, &ctx);
        assert_eq!(found.map(|m| (m.target_node_id, m.confidence, m.resolved_by)), Some(("render".into(), 0.8, ResolvedBy::InstanceMethod)));
    }

    // Fork name-matcher.ts:31214-31215: the constructor must be unique.
    #[test]
    fn zit_es5_prototype_method_ambiguous_constructor() {
        let (mut ctx, r) = fixture("function Params() {}\nParams.prototype.render = function render() {};\n", Language::Javascript);
        ctx.add_node(node("other-ctor", NodeKind::Function, "Params", "Params", "src/other.js", Language::Javascript, 1));
        assert!(es5_prototype_method("Params", "render", &r, &ctx).is_none());
    }

    // Fork name-matcher.ts:31216-31221: two prototype definitions do not choose one.
    #[test]
    fn zit_es5_prototype_method_ambiguous_method() {
        let (mut ctx, r) = fixture("function Params() {}\nParams.prototype.render = function render() {};\nParams.prototype.render = function render() {};\n", Language::Javascript);
        ctx.add_node(node("other-render", NodeKind::Function, "render", "render", "src/params.js", Language::Javascript, 3));
        assert!(es5_prototype_method("Params", "render", &r, &ctx).is_none());
    }

    // Fork name-matcher.ts:31216-31218: the candidate's own start line must mention prototype.
    #[test]
    fn zit_es5_prototype_method_rejects_other_line() {
        let (ctx, r) = fixture("function Params() {}\nfunction render() {}\nParams.prototype.other = 1;\n", Language::Javascript);
        assert!(es5_prototype_method("Params", "render", &r, &ctx).is_none());
    }

    // Fork name-matcher.ts:31217-31218: prototype is matched at word boundaries.
    #[test]
    fn zit_es5_prototype_method_rejects_prototype_underscore() {
        let (ctx, r) = fixture("function Params() {}\nParams.prototype_x.render = function render() {};\n", Language::Javascript);
        assert!(es5_prototype_method("Params", "render", &r, &ctx).is_none());
    }

    // Fork name-matcher.ts:31214-31215: constructors from another language family do not count.
    #[test]
    fn zit_es5_prototype_method_rejects_other_language_constructor() {
        let (ctx, r) = fixture("function Params() {}\nParams.prototype.render = function render() {};\n", Language::Python);
        assert!(es5_prototype_method("Params", "render", &r, &ctx).is_none());
    }
}
