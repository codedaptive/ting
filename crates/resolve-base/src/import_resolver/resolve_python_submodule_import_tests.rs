// codechi:test rit
//! `resolve_python_submodule_import`: Python import bindings to their module files.

use super::test_fixture::{project, python_ref};
use super::JsImportResolver;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

#[test]
fn zut_python_submodule_import_links_the_submodule_file() {
    let ctx = project(
        &[
            ("main.py", "from pkg import certs\n"),
            ("pkg/__init__.py", ""),
            ("pkg/certs.py", ""),
        ],
        vec![],
    );
    let found = JsImportResolver::new()
        .resolve_python_submodule_import(&python_ref("main.py", "certs", 1, 0), &ctx);
    assert_eq!(
        found.map(|r| r.target_node_id).as_deref(),
        Some("pkg/certs.py@pkg/certs.py:1")
    );
}

#[test]
fn zut_python_submodule_import_links_bare_package_but_leaves_calls_and_own_file() {
    let ctx = project(
        &[
            ("main.py", "from pkg import certs\nimport pkg\n"),
            ("pkg/__init__.py", ""),
            ("pkg/certs.py", "from . import certs\n"),
        ],
        vec![],
    );
    let resolver = JsImportResolver::new();
    let mut call = python_ref("main.py", "certs", 1, 0);
    call.reference_kind = ReferenceKind::Edge(EdgeKind::Calls);
    assert!(resolver
        .resolve_python_submodule_import(&call, &ctx)
        .is_none());
    assert_eq!(
        resolver
            .resolve_python_submodule_import(&python_ref("main.py", "pkg", 2, 0), &ctx)
            .map(|r| r.target_node_id)
            .as_deref(),
        Some("pkg/__init__.py@pkg/__init__.py:1")
    );
    assert!(resolver
        .resolve_python_submodule_import(&python_ref("pkg/certs.py", "certs", 1, 0), &ctx)
        .is_none());
}

#[test]
fn zut_python_bare_import_targets_package_init_with_sibling_module() {
    let ctx = project(
        &[("main.py", "import lib\n"), ("lib/__init__.py", ""), ("lib/tool.py", "")],
        vec![],
    );
    assert_eq!(
        JsImportResolver::new()
            .resolve_python_submodule_import(&python_ref("main.py", "lib", 1, 0), &ctx)
            .map(|r| r.target_node_id)
            .as_deref(),
        Some("lib/__init__.py@lib/__init__.py:1")
    );
}

#[test]
fn zut_python_bare_import_without_project_module_returns_none() {
    let ctx = project(&[("main.py", "import os\n")], vec![]);
    assert!(JsImportResolver::new()
        .resolve_python_submodule_import(&python_ref("main.py", "os", 1, 0), &ctx)
        .is_none());
}

#[test]
fn zut_python_bare_dotted_import_binds_last_segment_to_module() {
    let ctx = project(&[("main.py", "import a.b.c\n"), ("a/b/c.py", "")], vec![]);
    assert_eq!(
        JsImportResolver::new()
            .resolve_python_submodule_import(&python_ref("main.py", "c", 1, 0), &ctx)
            .map(|r| r.target_node_id)
            .as_deref(),
        Some("a/b/c.py@a/b/c.py:1")
    );
}

#[test]
fn zut_python_bare_import_of_own_module_returns_none() {
    let ctx = project(&[("pkg/__init__.py", "import pkg\n")], vec![]);
    assert!(JsImportResolver::new()
        .resolve_python_submodule_import(&python_ref("pkg/__init__.py", "pkg", 1, 0), &ctx)
        .is_none());
}

#[test]
fn zut_python_bare_import_alias_targets_package_init() {
    let ctx = project(
        &[("main.py", "import lib as l\n"), ("lib/__init__.py", "")],
        vec![],
    );
    assert_eq!(
        JsImportResolver::new()
            .resolve_python_submodule_import(&python_ref("main.py", "l", 1, 0), &ctx)
            .map(|r| r.target_node_id)
            .as_deref(),
        Some("lib/__init__.py@lib/__init__.py:1")
    );
}
