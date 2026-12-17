// codechi:test zut
use super::spring_config_nodes::spring_config_nodes;
use ::shared::{Language, NodeKind};

// Fork config-secret-redaction.test.ts:26-82.
#[test]
fn zut_properties_keys_are_nodes_without_secret_metadata() {
    let result = spring_config_nodes("src/main/resources/application.properties", "server.port=8080\nspring.datasource.password=secret123\n", 0);
    assert!(result.references.is_empty());
    assert_eq!(result.nodes.len(), 2);
    let n = &result.nodes[1];
    assert_eq!(n.id, "spring-config:src/main/resources/application.properties:2:spring.datasource.password");
    assert_eq!(n.name, "password");
    assert_eq!(n.qualified_name, "spring.datasource.password");
    assert_eq!(n.signature.as_deref(), Some("spring.datasource.password"));
    assert_eq!(n.docstring, None);
    assert_eq!((n.kind, n.language), (NodeKind::Constant, Language::Properties));
    assert_eq!((n.start_line, n.end_line, n.start_column, n.end_column), (2, 2, 0, 9));
}

// Fork frameworks-integration.test.ts:638-692; config-secret-redaction.test.ts:42-43,68-82.
#[test]
fn zut_yaml_leaves_have_dotted_keys_and_never_store_values() {
    let result = spring_config_nodes("application.yml", "app:\n  cache:\n    name:\n      user-token: \"secret123\"\n    enabled: true\ndb:\n  url: \"jdbc:mysql://localhost/x\"\n", 0);
    assert_eq!(result.nodes.iter().map(|n| n.qualified_name.as_str()).collect::<Vec<_>>(), ["app.cache.name.user-token", "app.cache.enabled", "db.url"]);
    let n = &result.nodes[0];
    assert_eq!(n.id, "spring-config:application.yml:4:app.cache.name.user-token");
    assert_eq!(n.name, "user-token");
    assert_eq!(n.signature.as_deref(), Some("app.cache.name.user-token"));
    assert_eq!(n.docstring, None);
    assert_eq!((n.kind, n.language, n.start_line, n.end_column), (NodeKind::Constant, Language::Yaml, 4, 9));
}

// Fork java.ts:382-405.
#[test]
fn zut_properties_comments_and_lines_without_separator_are_ignored() {
    let result = spring_config_nodes("application.properties", "# hidden=x\n! hidden=y\nmissing\nkey : value\nempty=\n", 0);
    assert_eq!(result.nodes.iter().map(|n| n.qualified_name.as_str()).collect::<Vec<_>>(), ["key", "empty"]);
    assert_eq!(result.nodes.iter().map(|n| n.start_line).collect::<Vec<_>>(), [4, 5]);
}
