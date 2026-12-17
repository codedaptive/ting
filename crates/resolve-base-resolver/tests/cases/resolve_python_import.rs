//! `resolve_python_import`, through `resolve_via_import`: Python references chased through their file's imports.

use resolve_base_resolver::JsImportResolver;
use crate::fixtures::{project, python_decl};
use resolve_base_model::test_support::uref;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::NodeKind;
use ::shared_model::ReferenceKind;

fn python_call(file: &str, name: &str, line: u32) -> resolve_base_model::types::UnresolvedRef {
    uref(
        "caller",
        name,
        ReferenceKind::Edge(EdgeKind::Calls),
        file,
        Language::Python,
        line,
    )
}

fn assert_python_target(
    ctx: &resolve_context_memory::MemoryContext,
    r: &resolve_base_model::types::UnresolvedRef,
    id: &str,
) {
    let found = JsImportResolver::new().resolve_via_import(r, ctx);
    assert_eq!(
        found.map(|r| (r.target_node_id, r.confidence, r.resolved_by)),
        Some((id.to_string(), 0.9, resolve_base_model::types::ResolvedBy::Import))
    );
}

#[test]
fn zut_python_chase_default_renamed_takes_the_default_guess_as_the_fork_does() {
    let ctx = project(
        &[
            ("main.py", "from pkg import renamed\nrenamed()\n"),
            ("pkg/__init__.py", "from .impl import default as renamed\n"),
            ("pkg/impl.py", "def first():\n    return 1\n\n\ndef default():\n    return 2\n"),
            ("other/thing.py", "def default(): pass\n"),
        ],
        vec![
            python_decl(NodeKind::Function, "first", "pkg/impl.py", 1, "first"),
            python_decl(NodeKind::Function, "default", "pkg/impl.py", 5, "default"),
            python_decl(NodeKind::Function, "default", "other/thing.py", 1, "default"),
        ],
    );
    assert_python_target(&ctx, &python_call("main.py", "renamed", 2), "first@pkg/impl.py:1");
}

#[test]
fn zut_python_chase_submodule_renamed_by_the_package_takes_the_namesake_as_the_fork_does() {
    let ctx = project(
        &[
            ("main.py", "from pkg import certs\n"),
            ("pkg/__init__.py", "from . import real as certs\n"),
            ("pkg/real.py", "def where(): pass\n"),
            ("pkg/certs.py", "def where(): pass\n"),
        ],
        vec![
            python_decl(NodeKind::Function, "where", "pkg/real.py", 1, "where"),
            python_decl(NodeKind::Function, "where", "pkg/certs.py", 1, "where"),
        ],
    );
    assert_python_target(
        &ctx,
        &crate::fixtures::python_ref("main.py", "certs", 1, 0),
        "pkg/certs.py@pkg/certs.py:1",
    );
}

#[test]
fn zut_python_chase_calls_and_imports_follow_package_reexport() {
    let ctx = project(
        &[
            (
                "main.py",
                "from pkg import foo\n\n\ndef run():\n    foo()\n",
            ),
            ("pkg/__init__.py", "from .impl import foo\n"),
            ("pkg/impl.py", "def foo():\n    return 1\n"),
            ("other/thing.py", "def foo(): pass\n"),
        ],
        vec![
            python_decl(NodeKind::Function, "foo", "pkg/impl.py", 1, "foo"),
            python_decl(NodeKind::Function, "foo", "other/thing.py", 1, "foo"),
        ],
    );
    for r in [
        python_call("main.py", "foo", 5),
        crate::fixtures::python_ref("main.py", "foo", 1, 0),
        crate::fixtures::python_ref("pkg/__init__.py", "foo", 1, 0),
    ] {
        assert_python_target(&ctx, &r, "foo@pkg/impl.py:1");
    }
}

mod reexports;
mod submodules;
mod module_calls;
