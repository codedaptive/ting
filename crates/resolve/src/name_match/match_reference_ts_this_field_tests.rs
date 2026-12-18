// codechi:test rit
//! TypeScript this-field calls, fork name-matcher.ts:24401-24402,24961-24974,30699-30718,30821-30872.

use ::resolve_base::context::MemoryContext;
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language};

const FILE: &str = "src/service.ts";

mod integration {
    use super::*;
    use crate::driver::ReferenceResolver;

    const C1: &str = "class Service {\n    register() {\n        scheduler.shared.register();\n    }\n}\n";
    const C2A: &str = "class Service {\n    next: Service;\n    register() {\n        this.next.register();\n    }\n}\n";
    const C2B: &str = "class Other {\n    register() {}\n}\nclass Service {\n    next: Other;\n    register() {\n        this.next.register();\n    }\n}\n";
    const C3: &str = "class Service {\n    constructor() {\n        this.child = new Service();\n    }\n    register() {\n        this.child.register();\n    }\n}\n";
    const C3D: &str = "class Service {\n    child: Service;\n    constructor() {\n        this.child = new Service();\n    }\n    register() {\n        this.child.register();\n    }\n}\n";
    const C4: &str = "class Service {\n    a: Service;\n    b: Service;\n    register() {\n        this.a.b.register();\n    }\n}\n";

    fn fixture(source: &str, reference: &str, target: Option<&str>) {
        let found = ::extract::extract_file(FILE, source, Language::Typescript).unwrap();
        let calls: Vec<_> = found.unresolved_references.iter().filter(|r| r.reference_kind == EdgeKind::Calls.into()).collect();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].reference_name, reference);
        let mut ctx = MemoryContext::default();
        ctx.add_file(FILE, source);
        for n in &found.nodes { ctx.add_node(n.clone()); }
        let done = ReferenceResolver::new(&ctx).resolve_all(&found.unresolved_references);
        let matches: Vec<_> = done.resolved.iter().filter(|r| r.original.reference_kind == EdgeKind::Calls.into()).collect();
        if let Some(target) = target {
            assert_eq!(matches.len(), 1, "resolved calls: {matches:?}");
            let caller = found.nodes.iter().find(|n| n.id == matches[0].original.from_node_id).unwrap();
            let callee = found.nodes.iter().find(|n| n.id == matches[0].target_node_id).unwrap();
            assert_eq!(caller.qualified_name, "Service::register");
            assert_eq!(callee.qualified_name, target);
            assert_eq!(matches[0].confidence, 0.85);
            assert_eq!(matches[0].resolved_by, ResolvedBy::InstanceMethod);
        } else {
            assert!(matches.is_empty(), "resolved calls: {matches:?}");
        }
    }

    // Fork :24961-24974; probe c1 has no calls edge.
    #[test] #[ignore = "wider than a unit test: runs the extract crate"] fn zit_c1_scheduler_shared_has_no_edge() { fixture(C1, "scheduler.shared.register", None); }
    // Fork :24974,30699-30718,31041; probe c2a.
    #[test] #[ignore = "wider than a unit test: runs the extract crate"] fn zit_c2a_typed_self_call() { fixture(C2A, "this.next.register", Some("Service::register")); }
    // Fork :24974,30699-30718,31041; probe c2b.
    #[test] #[ignore = "wider than a unit test: runs the extract crate"] fn zit_c2b_typed_other_call() { fixture(C2B, "this.next.register", Some("Other::register")); }
    // Fork :24974,30139,30699-30718,31041; probe c3.
    #[test] #[ignore = "wider than a unit test: runs the extract crate"] fn zit_c3_constructed_self_call() { fixture(C3, "this.child.register", Some("Service::register")); }
    // Fork :24974,30138,30699-30718,31041; probe c3d.
    #[test] #[ignore = "wider than a unit test: runs the extract crate"] fn zit_c3d_declared_and_constructed_self_call() { fixture(C3D, "this.child.register", Some("Service::register")); }
    // Fork :24961-24974; probe c4 has no calls edge.
    #[test] #[ignore = "wider than a unit test: runs the extract crate"] fn zit_c4_two_links_have_no_edge() { fixture(C4, "register", None); }
}

mod unit {
    use super::*;
    use crate::driver::go::GoMemo;
    use crate::name_match::{match_reference, ExactNameMemo};
    use crate::rust::RustMemo;
    use crate::swift::type_visibility::SwiftMemo;
    use ::resolve_base::import_resolver::JsImportResolver;
    use ::resolve_base::test_support::{node, uref};
    use ::shared::NodeKind;

    fn hand(language: Language, declaration: &str, name: &str) -> Option<String> {
        let mut ctx = MemoryContext::default();
        ctx.add_file(FILE, &format!("class Service {{\n    {declaration}\n    register() {{\n        {name}();\n    }}\n}}\n"));
        let mut cls = node("service", NodeKind::Class, "Service", "Service", FILE, language, 1);
        cls.end_line = 6;
        ctx.add_node(cls);
        let mut caller = node("caller", NodeKind::Method, "register", "Service::register", FILE, language, 3);
        caller.end_line = 5;
        ctx.add_node(caller);
        let r = uref("caller", name, EdgeKind::Calls.into(), FILE, language, 4);
        match_reference(&r, &ctx, &SwiftMemo::default(), &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default(), &JsImportResolver::new()).map(|r| r.target_node_id)
    }

    // Fork :24974 and :4423-4427: a dotted field call is not a collapsed bare self-target.
    #[test] fn zut_collapsed_self_target_does_not_refuse_typescript_field_call() {
        assert_eq!(hand(Language::Typescript, "next: Service;", "this.next.register").as_deref(), Some("caller"));
    }
    // Fork :24966-24974 includes JavaScript.
    #[test] fn zut_javascript_field_call_keeps_caller() {
        assert_eq!(hand(Language::Javascript, "next: Service;", "this.next.register").as_deref(), Some("caller"));
    }
    // Fork :24966-24974 includes TSX.
    #[test] fn zut_tsx_field_call_keeps_caller() {
        assert_eq!(hand(Language::Tsx, "next: Service;", "this.next.register").as_deref(), Some("caller"));
    }
    // Fork :24966-24974 includes JSX.
    #[test] fn zut_jsx_field_call_keeps_caller() {
        assert_eq!(hand(Language::Jsx, "next: Service;", "this.next.register").as_deref(), Some("caller"));
    }
    // Fork :24966-24974 excludes Vue.
    #[test] fn zut_vue_field_call_keeps_existing_none() {
        assert_eq!(hand(Language::Vue, "next: Service;", "this.next.register"), None);
    }
    // Fork :24974 and :30821-30872: dotted fields have no fallback.
    #[test] fn zut_multiple_fields_do_not_fall_through() {
        assert_eq!(hand(Language::Typescript, "a: Service;", "this.a.b.register"), None);
    }
    // Fork :24448-24454 makes the private-field shape exclusive.
    #[test] fn zut_private_field_does_not_fall_through() {
        assert_eq!(hand(Language::Typescript, "#next: Service;", "this.#next.register"), None);
    }
    // Fork :24455-24459 makes the element-field shape exclusive.
    #[test] fn zut_element_field_does_not_fall_through() {
        assert_eq!(hand(Language::Typescript, "next: Service[];", "this.next[].register"), None);
    }

    fn array_field_answer() -> Option<::resolve_base::types::ResolvedRef> {
        let mut ctx = MemoryContext::default();
        ctx.add_file(FILE, "class Item {\n register() {}\n}\nclass Service {\n items: Item[];\n run() { this.items.register(); }\n}\n");
        for (id, kind, name, qualified, start, end) in [
            ("item", NodeKind::Class, "Item", "Item", 1, 3),
            ("item-register", NodeKind::Method, "register", "Item::register", 2, 2),
            ("service", NodeKind::Class, "Service", "Service", 4, 7),
            ("caller", NodeKind::Method, "run", "Service::run", 6, 6),
        ] {
            let mut n = node(id, kind, name, qualified, FILE, Language::Typescript, start);
            n.end_line = end;
            ctx.add_node(n);
        }
        let r = uref("caller", "this.items.register", EdgeKind::Calls.into(), FILE, Language::Typescript, 6);
        match_reference(&r, &ctx, &SwiftMemo::default(), &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default(), &JsImportResolver::new())
    }

    // Parity pin, the fork's answer now: fork :30382 records array but :30993-31069 ignores it for an ordinary field
    // call. Its twin `zut_array_field_call_is_not_an_element_method` (ignored) holds the correct answer, the fix
    // after parity.
    #[test] fn zut_array_field_call_follows_fork_element_type() {
        let found = array_field_answer().unwrap();
        assert_eq!(found.target_node_id, "item-register");
        assert_eq!(found.confidence, 0.85);
        assert_eq!(found.resolved_by, ResolvedBy::InstanceMethod);
    }
    // The fix after parity: the array, not its element, receives this call (fork :30382,30993-31069). Its twin
    // `zut_array_field_call_follows_fork_element_type` pins the fork's answer until then.
    #[test]
    #[ignore = "fork bug, fix after parity: an array field's call is the array's, not its element type's (name-matcher.ts:30993-31069 ignores array, :30382)"]
    fn zut_array_field_call_is_not_an_element_method() {
        assert!(array_field_answer().is_none());
    }

    // Fork :24974, :30821-30872 and :31031-31068: a type neither declared nor imported by the declaring file leaves
    // tsKnownTypeCall undefined, and resolveMethodOnType (:31068) answers the one `Missing::register`.
    #[test] fn zut_missing_type_falls_back_to_method_on_type() {
        let mut ctx = MemoryContext::default();
        ctx.add_file(FILE, "class Service {\n next: Missing;\n register() { this.next.register(); }\n}\n");
        let mut cls = node("service", NodeKind::Class, "Service", "Service", FILE, Language::Typescript, 1);
        cls.end_line = 4;
        ctx.add_node(cls);
        let mut caller = node("caller", NodeKind::Method, "register", "Service::register", FILE, Language::Typescript, 3);
        caller.end_line = 3;
        ctx.add_node(caller);
        ctx.add_node(node("other", NodeKind::Class, "Missing", "Missing", "src/other.ts", Language::Typescript, 1));
        let mut method = node("method", NodeKind::Method, "register", "Missing::register", "src/other.ts", Language::Typescript, 2);
        method.end_line = 2;
        ctx.add_node(method);
        let r = uref("caller", "this.next.register", EdgeKind::Calls.into(), FILE, Language::Typescript, 3);
        let found = match_reference(&r, &ctx, &SwiftMemo::default(), &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default(), &JsImportResolver::new());
        assert_eq!(found.map(|f| (f.target_node_id, f.confidence, f.resolved_by)), Some(("method".to_string(), 0.85, ResolvedBy::InstanceMethod)));
    }
}
