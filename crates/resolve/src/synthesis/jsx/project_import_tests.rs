// codechi:test rit
use ::resolve_base::context::MemoryContext;
use ::resolve_base::project_config::ProjectConfig;
use ::resolve_base::test_support::node;
use ::resolve_base::types::ImportMapping;
use ::shared::{Language, NodeKind};

use super::project_import::project_import;

fn mapping(local: &str, exported: &str, (is_default, is_namespace): (bool, bool), module: &str) -> ImportMapping {
    ImportMapping {
        local_name: local.into(),
        exported_name: exported.into(),
        source: format!("./{local}"),
        is_default,
        is_namespace,
        resolved_path: Some(module.into()),
    }
}

fn ctx() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for module in ["src/Card.jsx", "src/List.jsx", "src/NS.jsx"] {
        ctx.add_node(node(module, NodeKind::File, module, module, module, Language::Jsx, 1));
    }
    ctx
}

#[test]
fn a_default_or_named_import_of_an_indexed_module() {
    // 4fdda779 callback-synthesizer.ts:2099-2106: `default` for a default import, else the imported name.
    let mappings = [
        mapping("Card", "Card", (true, false), "src/Card.jsx"),
        mapping("L", "List", (false, false), "src/List.jsx"),
        mapping("D", "default", (false, false), "src/List.jsx"),
    ];
    let read = |name| project_import(&ctx(), &ProjectConfig::default(), &mappings, name, "src/a.jsx");
    assert_eq!(read("Card"), Some(("src/Card.jsx".into(), "default".into())));
    assert_eq!(read("L"), Some(("src/List.jsx".into(), "List".into())));
    assert_eq!(read("D"), Some(("src/List.jsx".into(), "default".into())));
}

#[test]
fn a_namespace_an_unindexed_module_or_no_import_is_none() {
    // 4fdda779 callback-synthesizer.ts:2102-2104.
    let mappings = [
        mapping("NS", "NS", (false, true), "src/NS.jsx"),
        mapping("Bare", "Bare", (false, false), "src/Bare.jsx"),
    ];
    let read = |name| project_import(&ctx(), &ProjectConfig::default(), &mappings, name, "src/a.jsx");
    assert_eq!(read("NS"), None);
    assert_eq!(read("Bare"), None);
    assert_eq!(read("Other"), None);
}
