use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;

use tool_support_lookup::is_config_leaf_node;

#[test]
fn a_constant_in_yaml_or_properties_is_a_config_leaf() {
    let leaf = |kind, language| Node { language, ..shared_model::fixtures::node("a", kind, "db.password", "db.password", "app.yaml", shared_model::Language::Rust, 3) };
    assert!(is_config_leaf_node(&leaf(NodeKind::Constant, Language::Yaml)));
    assert!(is_config_leaf_node(&leaf(NodeKind::Constant, Language::Properties)));
    assert!(!is_config_leaf_node(&leaf(NodeKind::Variable, Language::Yaml)));
    assert!(!is_config_leaf_node(&leaf(NodeKind::Constant, Language::Rust)));
}
