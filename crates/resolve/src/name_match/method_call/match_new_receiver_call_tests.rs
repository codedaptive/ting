// codechi:test rit
mod integration {
    use super::super::match_new_receiver_call::match_new_receiver_call;
    use crate::swift::type_visibility::SwiftMemo;
    use ::resolve_base::import_resolver::JsImportResolver;
    use ::resolve_base::context::MemoryContext;
    use ::resolve_base::test_support::{node, uref};
    use ::resolve_base::types::{ResolvedBy, UnresolvedRef};
    use ::shared::{EdgeKind, Language, NodeKind};

    fn reference(name: &str) -> UnresolvedRef {
        uref("caller", name, EdgeKind::Calls.into(), "src/app.js", Language::Javascript, 2)
    }

    // Fork name-matcher.ts:31199-31210: an imported namespace pins the constructed class's method.
    #[test]
    fn zit_new_receiver_call_imported_namespace_class() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("src/app.js", "import * as m from './m';\nnew m.Logger().info();\n");
        ctx.add_file("src/m.js", "export class Logger { info() {} }\n");
        ctx.add_file("src/decoy.js", "export class Logger { info() {} }\n");
        ctx.add_node(node("caller", NodeKind::Function, "run", "run", "src/app.js", Language::Javascript, 1));
        for (path, class_id, method_id) in [("src/decoy.js", "decoy", "decoy-info"), ("src/m.js", "logger", "logger-info")] {
            let mut cls = node(class_id, NodeKind::Class, "Logger", "Logger", path, Language::Javascript, 1);
            cls.is_exported = Some(true);
            ctx.add_node(cls);
            ctx.add_node(node(method_id, NodeKind::Method, "info", "Logger::info", path, Language::Javascript, 1));
        }
        let found = match_new_receiver_call(&reference("new m.Logger().info"), &ctx, &SwiftMemo::default(), &JsImportResolver::new());
        assert_eq!(found.map(|m| (m.target_node_id, m.confidence, m.resolved_by)), Some(("logger-info".into(), 0.9, ResolvedBy::InstanceMethod)));
    }

    // Fork name-matcher.ts:31200-31221: no class method or constructor gives no edge.
    #[test]
    fn zit_new_receiver_call_no_class_or_es5_constructor() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("src/app.js", "new Missing().info();\n");
        ctx.add_node(node("other", NodeKind::Class, "Other", "Other", "src/other.js", Language::Javascript, 1));
        ctx.add_node(node("other-info", NodeKind::Method, "info", "Other::info", "src/other.js", Language::Javascript, 2));
        assert!(match_new_receiver_call(&reference("new Missing().info"), &ctx, &SwiftMemo::default(), &JsImportResolver::new()).is_none());
    }

    // Fork name-matcher.ts:31209-31221: without a class method the ES5 prototype fallback can bind.
    #[test]
    fn zit_new_receiver_call_es5_fallback() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("src/app.js", "new Params().render();\n");
        ctx.add_file("src/params.js", "function Params() {}\nParams.prototype.render = function render() {};\n");
        ctx.add_node(node("ctor", NodeKind::Function, "Params", "Params", "src/params.js", Language::Javascript, 1));
        ctx.add_node(node("render", NodeKind::Function, "render", "render", "src/params.js", Language::Javascript, 2));
        let found = match_new_receiver_call(&reference("new Params().render"), &ctx, &SwiftMemo::default(), &JsImportResolver::new());
        assert_eq!(found.map(|m| (m.target_node_id, m.confidence, m.resolved_by)), Some(("render".into(), 0.8, ResolvedBy::InstanceMethod)));
    }
}
