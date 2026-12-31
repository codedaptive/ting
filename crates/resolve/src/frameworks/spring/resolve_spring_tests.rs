// codechi:test rit
use super::resolve_spring::resolve_spring;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

// Fork frameworks.test.ts:1262-1330.
#[test]
fn zut_convention_resolution_excludes_other_languages_and_inheritance() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("customer", NodeKind::Class, "ExtCustomer", "src/main/model/ExtCustomer.java::ExtCustomer", "src/main/model/ExtCustomer.java", Language::Java, 3));
    for (lang, kind) in [(Language::Scala, EdgeKind::Extends), (Language::Scala, EdgeKind::References), (Language::Java, EdgeKind::Extends), (Language::Java, EdgeKind::Implements)] {
        let r = uref("caller", "ExtCustomer", ReferenceKind::Edge(kind), "B.java", lang, 5);
        assert!(resolve_spring(&r, &ctx).is_none());
    }
    let r = uref("caller", "ExtCustomer", ReferenceKind::Edge(EdgeKind::References), "B.java", Language::Java, 5);
    let answer = resolve_spring(&r, &ctx).unwrap();
    assert_eq!(answer.target_node_id, "customer");
    assert_eq!(answer.confidence, 0.7);
}

// Fork spring-route-handlers.test.ts:65-86,171-177; java.ts:61-67,741-751.
#[test]
fn zut_route_handler_uses_containing_annotation_span_not_nearest_overload() {
    let file = "src/main/java/com/example/SearchController.java";
    let mut ctx = MemoryContext::default();
    let mut first = node("find-all", NodeKind::Method, "find", "SearchController::find", file, Language::Java, 7);
    first.end_line = 15;
    ctx.add_node(first);
    ctx.add_node(node("find-one", NodeKind::Method, "find", "SearchController::find", file, Language::Java, 16));
    let r = uref("route:src/main/java/com/example/SearchController.java:12:GET:/find", "find", ReferenceKind::Edge(EdgeKind::References), file, Language::Java, 12);
    let answer = resolve_spring(&r, &ctx).unwrap();
    assert_eq!(answer.target_node_id, "find-all");
    assert_eq!(answer.confidence, 0.95);
    let r = uref("route:src/main/java/com/example/SearchController.java:16:GET:/find/{id}", "find", ReferenceKind::Edge(EdgeKind::References), file, Language::Java, 16);
    assert_eq!(resolve_spring(&r, &ctx).unwrap().target_node_id, "find-one");
}

// Fork frameworks-integration.test.ts:638-732; java.ts:73-89,106-135.
#[test]
fn zut_relaxed_key_and_prefix_bindings_choose_expected_config_leaf() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/main/resources/application.yml", "");
    ctx.add_file("src/main/resources/application.properties", "");
    ctx.add_node(node("token", NodeKind::Constant, "user-token", "app.cache.name.user-token", "src/main/resources/application.yml", Language::Yaml, 4));
    ctx.add_node(node("enabled", NodeKind::Constant, "enabled", "app.cache.enabled", "src/main/resources/application.yml", Language::Yaml, 5));
    ctx.add_node(node("retry", NodeKind::Constant, "retry-count", "app.retry-count", "src/main/resources/application.properties", Language::Properties, 1));
    let key = uref("binding", "app.retryCount", ReferenceKind::Edge(EdgeKind::References), "CacheConfig.java", Language::Java, 7);
    let answer = resolve_spring(&key, &ctx).unwrap();
    assert_eq!((answer.target_node_id.as_str(), answer.confidence), ("retry", 0.9));
    let prefix = uref("binding", "app.cache:prefix", ReferenceKind::Edge(EdgeKind::References), "CacheProperties.java", Language::Java, 3);
    let answer = resolve_spring(&prefix, &ctx).unwrap();
    assert_eq!((answer.target_node_id.as_str(), answer.confidence), ("enabled", 0.85));
}

// Fork frameworks-integration.test.ts:734-787; java.ts:106-135.
#[test]
fn zut_dotted_calls_and_non_java_references_do_not_bind_config_keys() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("application.yml", "");
    ctx.add_node(node("key", NodeKind::Constant, "process", "service.process", "application.yml", Language::Yaml, 2));
    let key = uref("binding", "service.process", ReferenceKind::Edge(EdgeKind::References), "Worker.java", Language::Java, 5);
    assert_eq!(resolve_spring(&key, &ctx).unwrap().target_node_id, "key");
    for (lang, kind) in [(Language::Java, EdgeKind::Calls), (Language::Scala, EdgeKind::References)] {
        let r = uref("caller", "service.process", ReferenceKind::Edge(kind), "Worker.java", lang, 6);
        assert!(resolve_spring(&r, &ctx).is_none());
    }
}

// Fork java.ts:121-134.
#[test]
fn zut_duplicate_profile_keys_prefer_base_file_at_lower_confidence() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("application-dev.yml", "");
    ctx.add_file("application.yml", "");
    ctx.add_node(node("dev", NodeKind::Constant, "port", "server.port", "application-dev.yml", Language::Yaml, 2));
    ctx.add_node(node("base", NodeKind::Constant, "port", "server.port", "application.yml", Language::Yaml, 2));
    let r = uref("binding", "server.port", ReferenceKind::Edge(EdgeKind::References), "App.java", Language::Java, 1);
    let answer = resolve_spring(&r, &ctx).unwrap();
    assert_eq!((answer.target_node_id.as_str(), answer.confidence), ("base", 0.75));
}

// Fork spring-model-name-scope.test.ts:17-28,55-63.
#[test]
fn zut_nested_model_name_resolves_to_the_callers_own_file() {
    let own = "mall/model/OmsOrderExample.java";
    let other = "mall/model/CmsHelpCategoryExample.java";
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("other", NodeKind::Class, "Criteria", "com.macro.mall.model::CmsHelpCategoryExample::Criteria", other, Language::Java, 9));
    ctx.add_node(node("own", NodeKind::Class, "Criteria", "com.macro.mall.model::OmsOrderExample::Criteria", own, Language::Java, 9));
    let r = uref("method:own", "Criteria", ReferenceKind::Edge(EdgeKind::References), own, Language::Java, 5);
    assert_eq!(resolve_spring(&r, &ctx).unwrap().target_node_id, "own");
}
