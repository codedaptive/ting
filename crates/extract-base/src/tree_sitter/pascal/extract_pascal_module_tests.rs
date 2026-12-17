// codechi:test zit
use super::pascal_probe_tests_support::{find, with_pascal_at};
use super::pascal_test_extractor_tests_support::{contains, extract, node};
use ::shared::{Language, NodeKind};

// tree-sitter.ts:8955: a library is a module like a unit or a program.
#[test]
fn a_library_is_a_module() {
    let result = extract("library Lib;\nbegin\nend.");
    let module = node(&result, NodeKind::Module, "Lib", 1, 3);
    assert_eq!(module.language, Language::Pascal);
}

// tree-sitter.ts:8962-8966: the module is not pushed, so the sections' declarations belong to the file.
#[test]
fn the_sections_declarations_belong_to_the_file_not_the_module() {
    let result = extract("unit Test;\ninterface\nconst\n  Max = 1;\nimplementation\nend.");
    let file = node(&result, NodeKind::File, "Test.pas", 1, 6);
    let module = node(&result, NodeKind::Module, "Test", 1, 6);
    let constant = node(&result, NodeKind::Constant, "Max", 4, 4);
    contains(&result, file, constant);
    assert!(!result.edges.iter().any(|e| e.source == module.id && e.target == constant.id));
}

/// The module `extract_pascal_module` makes of a node with no `moduleName` (an `implementation`), in a file at `path`.
fn fallback_name(path: &str) -> Option<String> {
    with_pascal_at(path, "unit Test;\ninterface\nimplementation\nend.", false, |ctx, root| {
        ctx.extract_pascal_module(find(root, "implementation", 0));
        ctx.result.nodes.iter().find(|n| n.kind == NodeKind::Module).map(|n| n.name.clone())
    })
}

// tree-sitter.ts:8962: `path.basename(this.filePath).replace(/\.[^.]+$/, '')`.
#[test]
fn with_no_module_name_the_file_name_less_its_extension_names_it() {
    assert_eq!(fallback_name("src/My.Unit.pas").as_deref(), Some("My.Unit"));
    assert_eq!(fallback_name("src/README").as_deref(), Some("README"));
    assert_eq!(fallback_name("src/Trailing.").as_deref(), Some("Trailing."));
}

// `.pas` loses its whole name to the regex: an empty name makes no node.
#[test]
fn a_file_named_only_by_its_extension_makes_no_module() {
    assert_eq!(fallback_name("src/.pas"), None);
}
