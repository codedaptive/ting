// codechi:test zit
//! Python import path resolution.

use super::test_fixture::project;
use super::JsImportResolver;
use ::shared::Language;

#[test]
fn zut_python_chase_relative_path_resolves_but_stdlib_does_not() {
    let ctx = project(
        &[
            ("pkg/__init__.py", ""),
            ("pkg/impl.py", ""),
            ("main.py", ""),
        ],
        vec![],
    );
    let resolver = JsImportResolver::new();
    assert_eq!(
        resolver
            .resolve_path(&ctx, ".impl", "pkg/__init__.py", Language::Python)
            .as_deref(),
        Some("pkg/impl.py")
    );
    assert_eq!(
        resolver.resolve_path(&ctx, "os", "main.py", Language::Python),
        None
    );
}
