// codechi:test rit
use super::match_ts_this_field_call::match_ts_this_field_call;
use super::ts_field_memo::TsFieldMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, NodeKind};

const FILE: &str = "src/service.ts";

// Fork :24448-24459 takes these shapes exclusively; their field lookup is not ported.
#[test]
fn zut_private_and_element_fields_are_declined() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(FILE, "class Service {\n #next: Service;\n next: Service[];\n register() {\n this.#next.register(); this.next[0].register();\n }\n}\n");
    let mut cls = node("service", NodeKind::Class, "Service", "Service", FILE, Language::Typescript, 1);
    cls.end_line = 7;
    ctx.add_node(cls);
    let mut caller = node("caller", NodeKind::Method, "register", "Service::register", FILE, Language::Typescript, 4);
    caller.end_line = 6;
    ctx.add_node(caller);
    let private = uref("caller", "this.#next.register", EdgeKind::Calls.into(), FILE, Language::Typescript, 5);
    let element = uref("caller", "this.next[].register", EdgeKind::Calls.into(), FILE, Language::Typescript, 5);
    assert!(match_ts_this_field_call("#next", "register", &private, &ctx, &JsImportResolver::new(), &TsFieldMemo::default()).is_none());
    assert!(match_ts_this_field_call("next[]", "register", &element, &ctx, &JsImportResolver::new(), &TsFieldMemo::default()).is_none());
}
// Fork :30821-30872 needs a caller.
#[test]
fn zut_missing_caller_is_declined() {
    let ctx = MemoryContext::default();
    let r = uref("caller", "this.next.register", EdgeKind::Calls.into(), FILE, Language::Typescript, 4);
    assert!(match_ts_this_field_call("next", "register", &r, &ctx, &JsImportResolver::new(), &TsFieldMemo::default()).is_none());
}

fn answer(ctx: &MemoryContext) -> Option<::resolve_base::types::ResolvedRef> {
    let r = uref("caller", "this.next.register", EdgeKind::Calls.into(), FILE, Language::Typescript, 4);
    match_ts_this_field_call("next", "register", &r, ctx, &JsImportResolver::new(), &TsFieldMemo::default())
}
// Fork :30610-30625 walks supertypes to find the inherited method.
#[test] fn zut_base_walk_inherited_method_is_walked() {
    let mut ownless = MemoryContext::default();
    ownless.add_file(FILE, "class Service {\n next: Other;\n register() { this.next.register(); }\n}\nclass Other extends Base {}\nclass Base { register() {} }\n");
    for (id, kind, name, qn, line, end) in [("service", NodeKind::Class, "Service", "Service", 1, 4), ("caller", NodeKind::Method, "register", "Service::register", 3, 3), ("other", NodeKind::Class, "Other", "Other", 5, 5), ("base", NodeKind::Class, "Base", "Base", 6, 6), ("base-method", NodeKind::Method, "register", "Base::register", 6, 6)] {
        let mut n = node(id, kind, name, qn, FILE, Language::Typescript, line);
        n.end_line = end;
        ownless.add_node(n);
    }
    assert_eq!(
        answer(&ownless).map(|r| (r.target_node_id, r.confidence, r.resolved_by)),
        Some(("base-method".into(), 0.85, ResolvedBy::InstanceMethod)),
    );
}

    fn setup(declaration: &str, other_file: &str) -> MemoryContext {
        let mut ctx = MemoryContext::default();
        ctx.add_file(FILE, &format!("class Service {{\n {declaration}\n register() {{\n this.next.register();\n }}\n}}\n"));
        let mut cls = node("service", NodeKind::Class, "Service", "Service", FILE, Language::Typescript, 1);
        cls.end_line = 6;
        ctx.add_node(cls);
        let mut caller = node("caller", NodeKind::Method, "register", "Service::register", FILE, Language::Typescript, 3);
        caller.end_line = 5;
        ctx.add_node(caller);
        ctx.add_node(node("other", NodeKind::Class, "Other", "Other", other_file, Language::Typescript, 10));
        let mut method = node("other-method", NodeKind::Method, "register", "Other::register", other_file, Language::Typescript, 11);
        method.end_line = 12;
        ctx.add_node(method);
        ctx
    }

    // Fork :30821-30872,30699-30718,31041; probe c2a.
    #[test] fn zut_typed_self_method() {
        let found = answer(&setup("next: Service;", FILE)).unwrap();
        assert_eq!(found.target_node_id, "caller");
        assert_eq!(found.confidence, 0.85);
        assert_eq!(found.resolved_by, ResolvedBy::InstanceMethod);
    }
    // Fork :30821-30872,30699-30718,31041; probe c2b.
    #[test] fn zut_typed_other_method() {
        let found = answer(&setup("next: Other;", FILE)).unwrap();
        assert_eq!(found.target_node_id, "other-method");
        assert_eq!(found.confidence, 0.85);
        assert_eq!(found.resolved_by, ResolvedBy::InstanceMethod);
    }
    // Fork :30139,30821-30872; probe c3 constructor assignment.
    #[test] fn zut_constructed_self_method() {
        let found = answer(&setup("this.next = new Service();", FILE)).unwrap();
        assert_eq!(found.target_node_id, "caller");
    }
    // Fork :31014-31015: a type name not starting with an uppercase letter is not a type target, even one the file declares.
    #[test] fn zut_lowercase_type_is_declined() {
        let mut ctx = setup("next: service;", FILE);
        ctx.add_file(FILE, "class Service {\n next: service;\n register() {\n this.next.register();\n }\n}\nclass service {\n register() {}\n}\n");
        let mut cls = node("lowercase", NodeKind::Class, "service", "service", FILE, Language::Typescript, 7);
        cls.end_line = 9;
        ctx.add_node(cls);
        let mut method = node("lowercase-method", NodeKind::Method, "register", "service::register", FILE, Language::Typescript, 8);
        method.end_line = 8;
        ctx.add_node(method);
        assert!(answer(&ctx).is_none());
    }
    // Fork :31014 and :30699-30718 resolve the last segment in the local file.
    #[test] fn zut_dotted_type_resolves_local_class() {
        let mut ctx = setup("next: ns.Service;", FILE);
        let mut decoy = node("decoy", NodeKind::Method, "register", "Other::register", "src/decoy.ts", Language::Typescript, 2);
        decoy.end_line = 2;
        ctx.add_node(decoy);
        assert_eq!(answer(&ctx).map(|r| (r.target_node_id, r.confidence, r.resolved_by)), Some(("caller".into(), 0.85, ResolvedBy::InstanceMethod)));
    }
    // Fork :31068 falls through to resolveMethodOnType for the other file.
    #[test] fn zut_type_only_in_another_file_resolves_method() {
        let mut ctx = setup("next: Other;", "src/other.ts");
        let mut decoy = node("decoy", NodeKind::Method, "register", "Unrelated::register", FILE, Language::Typescript, 20);
        decoy.end_line = 20;
        ctx.add_node(decoy);
        assert_eq!(answer(&ctx).map(|r| (r.target_node_id, r.confidence, r.resolved_by)), Some(("other-method".into(), 0.85, ResolvedBy::InstanceMethod)));
    }
    // Fork :30867-30880 namesake lookup is outside this port.
    #[test] fn zut_owner_only_in_another_file_is_declined() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("src/other.ts", "class Service {\n next: Service;\n register() {}\n}\n");
        let mut caller = node("caller", NodeKind::Method, "register", "Service::register", FILE, Language::Typescript, 3);
        caller.end_line = 3;
        ctx.add_node(caller);
        let mut owner = node("owner", NodeKind::Class, "Service", "Service", "src/other.ts", Language::Typescript, 1);
        owner.end_line = 4;
        ctx.add_node(owner);
        let mut method = node("method", NodeKind::Method, "register", "Service::register", "src/other.ts", Language::Typescript, 3);
        method.end_line = 3;
        ctx.add_node(method);
        assert!(answer(&ctx).is_none());
    }
