// codechi:test zit
//! `python_package_binds`: whether a package's `__init__.py` binds what `from P import N` names.

use super::test_fixture::{project, python_decl};
use super::JsImportResolver;
use crate::context::MemoryContext;
use crate::types::ImportMapping;
use ::shared::NodeKind;

fn mapping(name: &str, source: &str, namespace: bool) -> ImportMapping {
    ImportMapping {
        local_name: name.into(),
        exported_name: if namespace { "*".into() } else { name.into() },
        source: source.into(),
        is_default: false,
        is_namespace: namespace,
        resolved_path: None,
    }
}

fn package() -> MemoryContext {
    project(
        &[
            ("main.py", ""),
            ("pkg/__init__.py", "from .bound import helper\n"),
            ("pkg/bound.py", "def helper(): pass\n"),
            ("pkg/certs.py", ""),
        ],
        vec![python_decl(
            NodeKind::Function,
            "helper",
            "pkg/bound.py",
            1,
            "helper",
        )],
    )
}

#[test]
fn zut_python_package_binds_a_name_its_init_re_exports() {
    assert!(JsImportResolver::new().python_package_binds(
        &mapping("helper", "pkg", false),
        "main.py",
        &package()
    ));
}

#[test]
fn zut_python_package_binds_not_a_name_its_init_lacks() {
    assert!(!JsImportResolver::new().python_package_binds(
        &mapping("certs", "pkg", false),
        "main.py",
        &package()
    ));
}

#[test]
fn zut_python_package_binds_nothing_through_a_plain_module_or_a_namespace() {
    let ctx = package();
    let resolver = JsImportResolver::new();
    assert!(!resolver.python_package_binds(
        &mapping("helper", "pkg.bound", false),
        "main.py",
        &ctx
    ));
    assert!(!resolver.python_package_binds(&mapping("pkg", "pkg", true), "main.py", &ctx));
}
