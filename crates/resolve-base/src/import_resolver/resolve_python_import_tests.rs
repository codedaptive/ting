// codechi:test rit
//! `resolve_python_import`, through `resolve_via_import`: Python references chased through their file's imports.

use super::js_import_resolver::JsImportResolver;
use super::test_fixture::{project, python_decl};
use crate::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

fn python_call(file: &str, name: &str, line: u32) -> crate::types::UnresolvedRef {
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
    ctx: &crate::context::MemoryContext,
    r: &crate::types::UnresolvedRef,
    id: &str,
) {
    let found = JsImportResolver::new().resolve_via_import(r, ctx);
    assert_eq!(
        found.map(|r| (r.target_node_id, r.confidence, r.resolved_by)),
        Some((id.to_string(), 0.9, crate::types::ResolvedBy::Import))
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
#[ignore = "fork-faithful, disputed: fork 4fdda779 import-resolver.ts:4382 gives first; correct answer"]
fn zut_correct_python_default_renamed_reaches_the_def_named_default() {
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
    assert_python_target(&ctx, &python_call("main.py", "renamed", 2), "default@pkg/impl.py:5");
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
        &super::test_fixture::python_ref("main.py", "certs", 1, 0),
        "pkg/certs.py@pkg/certs.py:1",
    );
}

#[test]
#[ignore = "fork-faithful, disputed: fork 4fdda779 import-resolver.ts:3814-3827 gives pkg/certs.py; correct answer"]
fn zut_correct_python_submodule_renamed_by_the_package_reaches_it() {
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
        &super::test_fixture::python_ref("main.py", "certs", 1, 0),
        "pkg/real.py@pkg/real.py:1",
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
        super::test_fixture::python_ref("main.py", "foo", 1, 0),
        super::test_fixture::python_ref("pkg/__init__.py", "foo", 1, 0),
    ] {
        assert_python_target(&ctx, &r, "foo@pkg/impl.py:1");
    }
}

#[test]
fn zut_python_chase_package_reexport_preserves_alias() {
    let ctx = project(
        &[
            ("main.py", "from pkg import renamed\nrenamed()\n"),
            ("pkg/__init__.py", "from .impl import bar as renamed\n"),
            ("pkg/impl.py", "def bar(): pass\n"),
            ("other/thing.py", "def bar(): pass\n"),
        ],
        vec![
            python_decl(NodeKind::Function, "bar", "pkg/impl.py", 1, "bar"),
            python_decl(NodeKind::Function, "bar", "other/thing.py", 1, "bar"),
        ],
    );
    assert_python_target(
        &ctx,
        &python_call("main.py", "renamed", 2),
        "bar@pkg/impl.py:1",
    );
}

#[test]
fn zut_python_chase_star_reexport_respects_explicit_all() {
    let ctx = project(
        &[
            (
                "main.py",
                "from pkg import shown, hidden\nshown()\nhidden()\n",
            ),
            ("pkg/__init__.py", "from .more import *\n"),
            (
                "pkg/more.py",
                "__all__ = [\"shown\"]\ndef shown(): pass\ndef hidden(): pass\n",
            ),
        ],
        vec![
            python_decl(NodeKind::Function, "shown", "pkg/more.py", 2, "shown"),
            python_decl(NodeKind::Function, "hidden", "pkg/more.py", 3, "hidden"),
        ],
    );
    assert_python_target(
        &ctx,
        &python_call("main.py", "shown", 2),
        "shown@pkg/more.py:2",
    );
    assert!(JsImportResolver::new()
        .resolve_via_import(&python_call("main.py", "hidden", 3), &ctx)
        .is_none());
}

#[test]
fn zut_python_chase_star_reexport_without_all_excludes_private_names() {
    let ctx = project(
        &[
            (
                "main.py",
                "from pkg import hidden, _private\nhidden()\n_private()\n",
            ),
            ("pkg/__init__.py", "from .more import *\n"),
            ("pkg/more.py", "def hidden(): pass\ndef _private(): pass\n"),
        ],
        vec![
            python_decl(NodeKind::Function, "hidden", "pkg/more.py", 1, "hidden"),
            python_decl(NodeKind::Function, "_private", "pkg/more.py", 2, "_private"),
        ],
    );
    assert_python_target(
        &ctx,
        &python_call("main.py", "hidden", 2),
        "hidden@pkg/more.py:1",
    );
    assert!(JsImportResolver::new()
        .resolve_via_import(&python_call("main.py", "_private", 3), &ctx)
        .is_none());
}

#[test]
fn zut_python_chase_barrel_comments_and_docstrings_do_not_reexport() {
    let ctx = project(
        &[
            ("main.py", "from pkg import phantom\nphantom()\n"),
            (
                "pkg/__init__.py",
                "# from .ghost import phantom\n\"\"\"\nfrom .ghost import phantom\n\"\"\"\n",
            ),
            ("pkg/ghost.py", "def phantom(): pass\n"),
        ],
        vec![python_decl(
            NodeKind::Function,
            "phantom",
            "pkg/ghost.py",
            1,
            "phantom",
        )],
    );
    assert!(JsImportResolver::new()
        .resolve_via_import(&python_call("main.py", "phantom", 2), &ctx)
        .is_none());
}

#[test]
fn zut_python_chase_submodules_and_package_bound_names_resolve_distinctly() {
    let ctx = project(
        &[
            (
                "main.py",
                "import lib\nfrom pkg import certs, helper\nfrom lib import tool as t\n",
            ),
            (
                "pkg/__init__.py",
                "from . import certs\nfrom .bound import helper\n",
            ),
            ("pkg/certs.py", ""),
            ("pkg/bound.py", "def helper(): pass\n"),
            ("pkg/helper.py", "def helper(): pass\n"),
            ("lib/__init__.py", ""),
            ("lib/tool.py", ""),
        ],
        vec![
            python_decl(NodeKind::Function, "helper", "pkg/bound.py", 1, "helper"),
            python_decl(NodeKind::Function, "helper", "pkg/helper.py", 1, "helper"),
        ],
    );
    for (name, line, target) in [
        ("certs", 2, "pkg/certs.py@pkg/certs.py:1"),
        ("helper", 2, "helper@pkg/bound.py:1"),
        ("t", 3, "lib/tool.py@lib/tool.py:1"),
    ] {
        assert_python_target(
            &ctx,
            &super::test_fixture::python_ref("main.py", name, line, 0),
            target,
        );
    }
}

#[test]
fn zut_correct_fork_links_a_bare_package_import_to_its_init() {
    let ctx = project(
        &[
            ("main.py", "import queuekit\n"),
            ("queuekit/__init__.py", ""),
        ],
        vec![],
    );
    assert_python_target(
        &ctx,
        &super::test_fixture::python_ref("main.py", "queuekit", 1, 0),
        "queuekit/__init__.py@queuekit/__init__.py:1",
    );
}

fn assert_module_member(ctx: &crate::context::MemoryContext, r: &crate::types::UnresolvedRef, id: &str) {
    let found = JsImportResolver::new().resolve_via_import(r, ctx);
    assert_eq!(found.map(|r| (r.target_node_id, r.confidence, r.resolved_by)),
        Some((id.to_string(), 0.85, crate::types::ResolvedBy::Import)));
}

fn scoped_function(name: &str, file: &str, start: u32, end: u32) -> ::shared::Node {
    let mut n = python_decl(NodeKind::Function, name, file, start, name);
    n.end_line = end;
    n
}

// Fork import-resolver.ts:3683-3696, 3731-3746, 3797-3800.
#[test]
fn zut_u3b_from_import_module_member() {
    let ctx = project(&[("main.py", "from pkg import ledger\nledger.append(1)\n"),
        ("pkg/__init__.py", ""), ("pkg/ledger.py", "def append(x): pass\n"),
        ("other.py", "def append(x): pass\n")], vec![
        python_decl(NodeKind::Function, "append", "pkg/ledger.py", 1, "append"),
        python_decl(NodeKind::Function, "append", "other.py", 1, "append")]);
    assert_module_member(&ctx, &python_call("main.py", "ledger.append", 2), "append@pkg/ledger.py:1");
}

// Fork import-resolver.ts:3691-3693, 3741-3746.
#[test]
fn zut_u3b_relative_module_member() {
    let ctx = project(&[("pkg/main.py", "from . import certs\ncerts.where()\n"),
        ("pkg/__init__.py", ""), ("pkg/certs.py", "def where(): pass\n"),
        ("other/certs.py", "def where(): pass\n")], vec![
        python_decl(NodeKind::Function, "where", "pkg/certs.py", 1, "where"),
        python_decl(NodeKind::Function, "where", "other/certs.py", 1, "where")]);
    assert_module_member(&ctx, &python_call("pkg/main.py", "certs.where", 2), "where@pkg/certs.py:1");
}

// Fork import-resolver.ts:3723-3729, 3747-3749.
#[test]
fn zut_u3b_spelled_out_module_path() {
    let ctx = project(&[("main.py", "import pkg.mod\npkg.mod.func()\n"),
        ("pkg/__init__.py", ""), ("pkg/mod.py", "def func(): pass\n"),
        ("other.py", "def func(): pass\n")], vec![
        python_decl(NodeKind::Function, "func", "pkg/mod.py", 1, "func"),
        python_decl(NodeKind::Function, "func", "other.py", 1, "func")]);
    assert_module_member(&ctx, &python_call("main.py", "pkg.mod.func", 2), "func@pkg/mod.py:1");
}

// Fork import-resolver.ts:3734-3743 (#1626).
#[test]
fn zut_u3b_alias_uses_exported_module_name() {
    let ctx = project(&[("main.py", "from pkg import mod as alias\nalias.f()\n"),
        ("pkg/__init__.py", ""), ("pkg/mod.py", "def f(): pass\n"),
        ("pkg/alias.py", "def f(): pass\n")], vec![
        python_decl(NodeKind::Function, "f", "pkg/mod.py", 1, "f"),
        python_decl(NodeKind::Function, "f", "pkg/alias.py", 1, "f")]);
    assert_module_member(&ctx, &python_call("main.py", "alias.f", 2), "f@pkg/mod.py:1");
}

// Fork import-resolver.ts:3767-3786.
#[test]
fn zut_u3b_call_descends_to_submodule() {
    let ctx = project(&[("main.py", "from pkg import utils\nutils.helpers.do_x()\n"),
        ("pkg/__init__.py", ""), ("pkg/utils/__init__.py", ""),
        ("pkg/utils/helpers.py", "def do_x(): pass\n"), ("other.py", "def do_x(): pass\n")], vec![
        python_decl(NodeKind::Function, "do_x", "pkg/utils/helpers.py", 1, "do_x"),
        python_decl(NodeKind::Function, "do_x", "other.py", 1, "do_x")]);
    assert_module_member(&ctx, &python_call("main.py", "utils.helpers.do_x", 2), "do_x@pkg/utils/helpers.py:1");
}

// Fork import-resolver.ts:3783-3789.
#[test]
fn zut_u3b_call_resolves_qualified_class_method() {
    let ctx = project(&[("main.py", "from pkg import mod\nmod.Klass.run()\n"),
        ("pkg/__init__.py", ""), ("pkg/mod.py", "class Klass:\n    def run(self): pass\nclass Other:\n    def run(self): pass\n")], vec![
        python_decl(NodeKind::Class, "Klass", "pkg/mod.py", 1, "Klass"),
        python_decl(NodeKind::Method, "run", "pkg/mod.py", 2, "Klass::run"),
        python_decl(NodeKind::Method, "run", "pkg/mod.py", 4, "Other::run")]);
    assert_module_member(&ctx, &python_call("main.py", "mod.Klass.run", 2), "run@pkg/mod.py:2");
}

// Fork import-resolver.ts:3767-3773, 3783-3794.
#[test]
fn zut_u3b_missing_method_is_not_class_or_other_method() {
    let ctx = project(&[("main.py", "from pkg import mod\nmod.Klass.run()\n"),
        ("pkg/__init__.py", ""), ("pkg/mod.py", "class Klass: pass\nclass Other:\n    def run(self): pass\n")], vec![
        python_decl(NodeKind::Class, "Klass", "pkg/mod.py", 1, "Klass"),
        python_decl(NodeKind::Class, "Other", "pkg/mod.py", 2, "Other"),
        python_decl(NodeKind::Method, "run", "pkg/mod.py", 3, "Other::run")]);
    assert!(JsImportResolver::new().resolve_via_import(&python_call("main.py", "mod.Klass.run", 2), &ctx).is_none());
}

// Fork import-resolver.ts:3755-3765, 3797-3800.
#[test]
fn zut_u3b_module_member_excludes_class_method() {
    let ctx = project(&[("main.py", "from pkg import mod\nmod.foo()\n"),
        ("pkg/__init__.py", ""), ("pkg/mod.py", "class Klass:\n    def foo(self): pass\n")], vec![
        python_decl(NodeKind::Class, "Klass", "pkg/mod.py", 1, "Klass"),
        python_decl(NodeKind::Method, "foo", "pkg/mod.py", 2, "Klass::foo")]);
    assert!(JsImportResolver::new().resolve_via_import(&python_call("main.py", "mod.foo", 2), &ctx).is_none());
}

// Fork import-resolver.ts:3751.
#[test]
fn zut_u3b_package_binding_blocks_submodule_mapping() {
    let ctx = project(&[("main.py", "from pkg import ledger\nledger.append(1)\n"),
        ("pkg/__init__.py", "ledger = object()\n"), ("pkg/ledger.py", "def append(x): pass\n")], vec![
        python_decl(NodeKind::Variable, "ledger", "pkg/__init__.py", 1, "ledger"),
        python_decl(NodeKind::Function, "append", "pkg/ledger.py", 1, "append")]);
    assert!(JsImportResolver::new().resolve_via_import(&python_call("main.py", "ledger.append", 2), &ctx).is_none());
}

// Fork import-resolver.ts:3649-3680, 3723-3729.
#[test]
fn zut_u3b_parameter_shadows_import() {
    let ctx = project(&[("main.py", "from pkg import ledger\ndef shadow(ledger):\n    ledger.append(2)\n"),
        ("pkg/__init__.py", ""), ("pkg/ledger.py", "def append(x): pass\n")], vec![
        scoped_function("shadow", "main.py", 2, 3),
        python_decl(NodeKind::Function, "append", "pkg/ledger.py", 1, "append")]);
    assert!(JsImportResolver::new().resolve_via_import(&python_call("main.py", "ledger.append", 3), &ctx).is_none());
}

// Fork import-resolver.ts:3710-3720.
#[test]
fn zut_u3b_function_local_module_alias() {
    let ctx = project(&[("main.py", "def run():\n    import pkg.ledger as lg\n    lg.append(1)\n"),
        ("pkg/__init__.py", ""), ("pkg/ledger.py", "def append(x): pass\n"),
        ("other.py", "def append(x): pass\n")], vec![
        scoped_function("run", "main.py", 1, 3),
        python_decl(NodeKind::Function, "append", "pkg/ledger.py", 1, "append"),
        python_decl(NodeKind::Function, "append", "other.py", 1, "append")]);
    assert_module_member(&ctx, &python_call("main.py", "lg.append", 3), "append@pkg/ledger.py:1");
}

// Fork import-resolver.ts:3703-3720: the local-alias branch returns the first member.
#[test]
fn zut_stage3_local_alias_dotted_call_returns_class() {
    let ctx = project(&[
        ("main.py", "def run():\n    import pkg.ledger as lg\n    lg.Klass.run()\n"),
        ("pkg/__init__.py", ""),
        ("pkg/ledger.py", "class Klass:\n    def run(self): pass\nclass Other:\n    def run(self): pass\n"),
    ], vec![
        scoped_function("run", "main.py", 1, 3),
        python_decl(NodeKind::Class, "Klass", "pkg/ledger.py", 1, "Klass"),
        python_decl(NodeKind::Method, "run", "pkg/ledger.py", 2, "Klass::run"),
        python_decl(NodeKind::Method, "run", "pkg/ledger.py", 4, "Other::run"),
    ]);
    assert_module_member(&ctx, &python_call("main.py", "lg.Klass.run", 3), "Klass@pkg/ledger.py:1");
}

// Fork import-resolver.ts:3683-3693, 3731-3743, 3797-3800.
#[test]
fn zut_stage3_bare_import_module_function() {
    let ctx = project(&[
        ("main.py", "import mod\n\n\ndef run():\n    mod.func()\n"),
        ("mod.py", "def func(): pass\n"),
        ("other.py", "def func(): pass\n"),
    ], vec![
        scoped_function("run", "main.py", 4, 5),
        python_decl(NodeKind::Function, "func", "mod.py", 1, "func"),
        python_decl(NodeKind::Function, "func", "other.py", 1, "func"),
    ]);
    assert_module_member(&ctx, &python_call("main.py", "mod.func", 5), "func@mod.py:1");
}

// Fork import-resolver.ts:3767-3774, 3797-3800.
#[test]
fn zut_u3b_non_call_uses_immediate_member() {
    let ctx = project(&[("main.py", "from pkg import mod\nx = mod.CONST.x\n"),
        ("pkg/__init__.py", ""), ("pkg/mod.py", "CONST = 1\n"),
        ("other.py", "CONST = 2\n")], vec![
        python_decl(NodeKind::Variable, "CONST", "pkg/mod.py", 1, "CONST"),
        python_decl(NodeKind::Variable, "CONST", "other.py", 1, "CONST")]);
    let mut r = python_call("main.py", "mod.CONST.x", 2);
    r.reference_kind = ReferenceKind::Edge(EdgeKind::References);
    assert_module_member(&ctx, &r, "CONST@pkg/mod.py:1");
}

// Fork import-resolver.ts:3693-3696, 3751-3753.
#[test]
fn zut_u3b_imported_value_is_not_module() {
    let ctx = project(&[("main.py", "from pkg.mod import helper\nhelper.attr()\n"),
        ("pkg/__init__.py", ""), ("pkg/mod.py", "def helper(): pass\n"),
        ("other.py", "def attr(): pass\n")], vec![
        python_decl(NodeKind::Function, "helper", "pkg/mod.py", 1, "helper"),
        python_decl(NodeKind::Function, "attr", "other.py", 1, "attr")]);
    assert!(JsImportResolver::new().resolve_via_import(&python_call("main.py", "helper.attr", 2), &ctx).is_none());
}

// Fork import-resolver.ts:3755-3765 permits module re-exports.
#[test]
fn zut_u3b_module_member_can_be_reexported() {
    let ctx = project(&[("main.py", "from pkg import mod\nmod.foo()\n"),
        ("pkg/__init__.py", ""), ("pkg/mod/__init__.py", "from .impl import foo\n"),
        ("pkg/mod/impl.py", "def foo(): pass\n"), ("other.py", "def foo(): pass\n")], vec![
        python_decl(NodeKind::Function, "foo", "pkg/mod/impl.py", 1, "foo"),
        python_decl(NodeKind::Function, "foo", "other.py", 1, "foo")]);
    assert_module_member(&ctx, &python_call("main.py", "mod.foo", 2), "foo@pkg/mod/impl.py:1");
}
