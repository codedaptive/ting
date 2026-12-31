// codechi:test rit
use super::resolve_spring_convention::resolve_spring_convention;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::UnresolvedRef;
use ::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

/// A context holding one declaration per `(id, kind, file)`, all named `name`, in that order.
fn declared(name: &str, decls: &[(&str, NodeKind, &str)]) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for (id, kind, file) in decls {
        ctx.add_node(node(id, *kind, name, &format!("{file}::{name}"), file, Language::Java, 3));
    }
    ctx
}

fn java_ref(name: &str) -> UnresolvedRef {
    uref("caller", name, ReferenceKind::Edge(EdgeKind::References), "src/main/web/Caller.java", Language::Java, 5)
}

fn pick(ctx: &MemoryContext, r: &UnresolvedRef) -> Option<(String, f64)> {
    resolve_spring_convention(r, ctx).map(|a| (a.target_node_id, a.confidence))
}

// Fork java.ts:146-170,532-533,539: services and repositories, class or interface, prefer their folders, 0.85.
#[test]
fn zut_services_and_repositories_take_classes_or_interfaces_in_their_folders() {
    let ctx = declared("UserService", &[("elsewhere", NodeKind::Interface, "src/a/UserService.java"), ("svc", NodeKind::Interface, "src/services/UserService.java")]);
    assert_eq!(pick(&ctx, &java_ref("UserService")), Some(("svc".to_string(), 0.85)));
    let ctx = declared("UserRepository", &[("elsewhere", NodeKind::Class, "src/a/UserRepository.java"), ("repo", NodeKind::Class, "src/repository/UserRepository.java")]);
    assert_eq!(pick(&ctx, &java_ref("UserRepository")), Some(("repo".to_string(), 0.85)));
}

// Fork java.ts:172-183,534,538: controllers are classes only, preferring the controller folders, 0.85.
#[test]
fn zut_controllers_take_classes_in_their_folders() {
    let ctx = declared("UserController", &[("elsewhere", NodeKind::Class, "src/a/UserController.java"), ("ctl", NodeKind::Class, "src/controllers/UserController.java")]);
    assert_eq!(pick(&ctx, &java_ref("UserController")), Some(("ctl".to_string(), 0.85)));
    let ctx = declared("UserController", &[("iface", NodeKind::Interface, "src/controller/UserController.java")]);
    assert_eq!(pick(&ctx, &java_ref("UserController")), None);
}

// Fork java.ts:185-196,535: a capitalized letters-only name takes a class, preferring the entity folders, 0.7.
#[test]
fn zut_entities_take_classes_in_their_folders() {
    let ctx = declared("Customer", &[("elsewhere", NodeKind::Class, "src/a/Customer.java"), ("entity", NodeKind::Class, "src/domain/Customer.java")]);
    assert_eq!(pick(&ctx, &java_ref("Customer")), Some(("entity".to_string(), 0.7)));
    let ctx = declared("customer", &[("lower", NodeKind::Class, "src/model/customer.java")]);
    assert_eq!(pick(&ctx, &java_ref("customer")), None);
}

// Fork java.ts:185-209,536: `AppConfig` is letters only, so pattern 4 answers first at 0.7; a name pattern 4
// rejects falls through to pattern 5's components and configs at 0.8.
#[test]
fn zut_components_and_configs_fall_through_to_pattern_five() {
    let ctx = declared("AppConfig", &[("cfg", NodeKind::Class, "src/config/AppConfig.java")]);
    assert_eq!(pick(&ctx, &java_ref("AppConfig")), Some(("cfg".to_string(), 0.7)));
    let ctx = declared("Http2Config", &[("elsewhere", NodeKind::Class, "src/a/Http2Config.java"), ("cfg", NodeKind::Class, "src/config/Http2Config.java")]);
    assert_eq!(pick(&ctx, &java_ref("Http2Config")), Some(("cfg".to_string(), 0.8)));
    let ctx = declared("Nav2Component", &[("cmp", NodeKind::Class, "src/components/Nav2Component.java")]);
    assert_eq!(pick(&ctx, &java_ref("Nav2Component")), Some(("cmp".to_string(), 0.8)));
}

// Fork java.ts:146-209: a name pattern 1 claims answers at 0.85, not at pattern 4's 0.7.
#[test]
fn zut_earlier_pattern_answers_first() {
    let ctx = declared("OrderService", &[("svc", NodeKind::Class, "src/model/OrderService.java")]);
    assert_eq!(pick(&ctx, &java_ref("OrderService")), Some(("svc".to_string(), 0.85)));
}

// Fork java.ts:143-144; frameworks.test.ts:1262-1330: Java and Kotlin only, never inheritance.
#[test]
fn zut_other_languages_and_inheritance_are_not_resolved() {
    let ctx = declared("UserService", &[("svc", NodeKind::Class, "src/service/UserService.java")]);
    for (language, kind) in [(Language::Scala, EdgeKind::References), (Language::Java, EdgeKind::Extends), (Language::Kotlin, EdgeKind::Implements)] {
        let r = uref("caller", "UserService", ReferenceKind::Edge(kind), "src/main/web/Caller.java", language, 5);
        assert_eq!(pick(&ctx, &r), None);
    }
}
