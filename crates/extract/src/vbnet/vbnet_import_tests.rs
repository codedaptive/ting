// codechi:test rit
use super::test_support::{first_of_kind, with_tree};
use super::vbnet_import;
use ::extract_base::tree_sitter::WalkSource;

/// (module, signature) of the file's one `Imports` statement.
fn import_of(source: &str) -> Option<(String, String)> {
    let mut out = None;
    with_tree(source, |root| {
        out = vbnet_import(first_of_kind(root, "imports_statement"), &WalkSource::utf8(source)).map(|i| (i.module_name, i.signature));
    });
    out
}

#[test]
fn zut_the_module_is_the_qualified_name() {
    assert_eq!(
        import_of("Imports System.Collections.Generic\n"),
        Some(("System.Collections.Generic".to_string(), "Imports System.Collections.Generic".to_string()))
    );
    assert_eq!(import_of("Imports System\n"), Some(("System".to_string(), "Imports System".to_string())));
}

#[test]
fn zut_an_alias_is_skipped_for_the_namespace_it_names() {
    assert_eq!(
        import_of("Imports Gen = System.Collections.Generic\n").map(|(module, _)| module).as_deref(),
        Some("System.Collections.Generic")
    );
}

#[test]
fn zut_hooked_imports_do_not_own_their_references() {
    let source = "Imports System\n";
    with_tree(source, |root| {
        assert!(!vbnet_import(first_of_kind(root, "imports_statement"), &WalkSource::utf8(source)).unwrap().handled_refs);
    });
}
