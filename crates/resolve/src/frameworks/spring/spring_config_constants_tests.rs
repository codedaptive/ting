// codechi:test rit
use super::spring_config_constants::spring_config_constants;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

// Fork java.ts:78-80,113-116: YAML and properties constants, in file order (the stand-in for getNodesByKind).
#[test]
fn zut_only_yaml_and_properties_constants_of_config_extension_files() {
    let mut ctx = MemoryContext::default();
    for file in ["x.properties", "notes.txt", "conf/APP.YAML", "application.yml", "App.java"] {
        ctx.add_file(file, "");
    }
    ctx.add_node(node("props", NodeKind::Constant, "k", "k", "x.properties", Language::Properties, 1));
    ctx.add_node(node("txt", NodeKind::Constant, "k", "k", "notes.txt", Language::Yaml, 1));
    ctx.add_node(node("upper", NodeKind::Constant, "k", "k", "conf/APP.YAML", Language::Yaml, 1));
    ctx.add_node(node("yml", NodeKind::Constant, "k", "k", "application.yml", Language::Yaml, 1));
    ctx.add_node(node("java-lang", NodeKind::Constant, "k", "k", "application.yml", Language::Java, 2));
    ctx.add_node(node("variable", NodeKind::Variable, "k", "k", "application.yml", Language::Yaml, 3));
    ctx.add_node(node("java", NodeKind::Constant, "K", "App::K", "App.java", Language::Java, 1));
    let ids: Vec<String> = spring_config_constants(&ctx).into_iter().map(|n| n.id).collect();
    assert_eq!(ids, ["yml", "upper", "props"]);
}

// Fork java.ts:78: a config file that is not indexed contributes nothing.
#[test]
fn zut_unindexed_config_files_are_not_read() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("yml", NodeKind::Constant, "k", "k", "application.yml", Language::Yaml, 1));
    assert!(spring_config_constants(&ctx).is_empty());
}
