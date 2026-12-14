use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use graph_reader::contracts::rows as row;

use tool_support_lookup::is_config_leaf_node;

#[test]
fn a_constant_in_yaml_or_properties_is_a_config_leaf() {
    let leaf = |kind, language| Node { language, ..row::node("a", kind, "db.password", "db.password", "app.yaml", shared::Language::Rust, 3) };
    assert!(is_config_leaf_node(&leaf(NodeKind::Constant, Language::Yaml)));
    assert!(is_config_leaf_node(&leaf(NodeKind::Constant, Language::Properties)));
    assert!(!is_config_leaf_node(&leaf(NodeKind::Variable, Language::Yaml)));
    assert!(!is_config_leaf_node(&leaf(NodeKind::Constant, Language::Rust)));
}
