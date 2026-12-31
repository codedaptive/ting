// codechi:test zit
use super::python_import_module_path;
use crate::types::ImportMapping;

fn mapping(local: &str, exported: &str, source: &str, is_namespace: bool) -> ImportMapping {
    ImportMapping {
        local_name: local.into(),
        exported_name: exported.into(),
        source: source.into(),
        is_default: false,
        is_namespace,
        resolved_path: None,
    }
}

// Mappings as the Python extractor writes them: `import a.b` is a namespace with exported name `*`.
#[test]
fn zut_namespace_import_names_its_source() {
    assert_eq!(python_import_module_path(&mapping("b", "*", "a.b", true)), "a.b");
    assert_eq!(python_import_module_path(&mapping("m", "*", "a.b", true)), "a.b");
}

// Fork index.ts:3709-3713, name-matcher.ts:1225-1226: an all-dots source takes the name with no `.` between.
#[test]
fn zut_dots_only_source_joins_without_a_dot() {
    assert_eq!(python_import_module_path(&mapping("mod", "mod", ".", false)), ".mod");
    assert_eq!(python_import_module_path(&mapping("mod", "mod", "..", false)), "..mod");
}

#[test]
fn zut_named_source_joins_with_a_dot() {
    assert_eq!(python_import_module_path(&mapping("mod", "mod", ".pkg", false)), ".pkg.mod");
    assert_eq!(python_import_module_path(&mapping("mod", "mod", "pkg", false)), "pkg.mod");
}

// Fork import-resolver.ts:3735-3741 (#1626): the module is the exported name, not the alias.
#[test]
fn zut_aliased_from_import_names_the_exported_module() {
    assert_eq!(python_import_module_path(&mapping("m", "mod", "pkg", false)), "pkg.mod");
    assert_eq!(python_import_module_path(&mapping("m", "mod", ".", false)), ".mod");
}

// Fork import-resolver.ts:3741: an exported `*` stands for the local name.
#[test]
fn zut_star_exported_name_stands_for_the_local_name() {
    assert_eq!(python_import_module_path(&mapping("mod", "*", "pkg", false)), "pkg.mod");
}
