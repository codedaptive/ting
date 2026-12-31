// codechi:test zit
use super::group_by_module::group_by_module;
use super::Impacted;
use crate::test_support::{changed, node};
use std::collections::HashMap;

fn at(id: &str, path: &str, depth: u32) -> Impacted {
    Impacted {
        node: node(id, path, "function", "L1-L2"),
        relation: "calls".into(),
        depth,
        questionable: false,
    }
}

#[test]
fn symbols_order_by_depth_then_path_and_the_shallowest_names_the_module() {
    let impacted = vec![
        at("deep", "lib/a.rs", 2),
        at("second", "lib/b.rs", 1),
        at("first", "lib/a.rs", 1),
    ];
    let (modules, tests) = group_by_module(&impacted, &[], &HashMap::new());
    assert!(tests.is_empty());
    let order: Vec<&str> = modules[0]
        .symbols
        .iter()
        .map(|s| s.node.id.as_str())
        .collect();
    assert_eq!(order, ["first", "second", "deep"]);
    assert_eq!(modules[0].label, "first");
    assert_eq!(modules[0].key, "lib/");
    assert_eq!(modules[0].files, ["lib/a.rs", "lib/b.rs"]);
}

#[test]
fn from_is_the_sorted_union_of_the_symbols_origins() {
    let impacted = vec![at("a", "lib/a.rs", 1), at("b", "lib/b.rs", 1)];
    let origins = HashMap::from([
        (
            "a".to_string(),
            vec!["src/z.rs".to_string(), "src/b.rs".to_string()],
        ),
        ("b".to_string(), vec!["src/b.rs".to_string()]),
    ]);
    let (modules, _) = group_by_module(&impacted, &[], &origins);
    assert_eq!(modules[0].from, ["src/b.rs", "src/z.rs"]);
}

#[test]
fn changed_files_are_left_out_and_test_only_modules_split() {
    let impacted = vec![
        at("own", "src/a.rs", 1),
        at("t", "tests/a.rs", 1),
        at("l", "lib/a.rs", 1),
    ];
    let (modules, tests) = group_by_module(&impacted, &[changed("src/a.rs")], &HashMap::new());
    assert_eq!(
        modules.iter().map(|m| m.key.as_str()).collect::<Vec<_>>(),
        ["lib/"]
    );
    assert_eq!(
        tests.iter().map(|m| m.key.as_str()).collect::<Vec<_>>(),
        ["tests/"]
    );
}

#[test]
fn modules_order_by_size_then_label() {
    let impacted = vec![
        at("zeta", "z/a.rs", 1),
        at("beta", "b/a.rs", 1),
        at("big1", "m/a.rs", 1),
        at("big2", "m/b.rs", 1),
    ];
    let (modules, _) = group_by_module(&impacted, &[], &HashMap::new());
    assert_eq!(
        modules.iter().map(|m| m.label.as_str()).collect::<Vec<_>>(),
        ["big1", "beta", "zeta"]
    );
}
