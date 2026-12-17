use super::*;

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
            &crate::fixtures::python_ref("main.py", name, line, 0),
            target,
        );
    }
}

pub(super) fn assert_module_member(ctx: &resolve_context_memory::MemoryContext, r: &resolve_base_model::types::UnresolvedRef, id: &str) {
    let found = JsImportResolver::new().resolve_via_import(r, ctx);
    assert_eq!(found.map(|r| (r.target_node_id, r.confidence, r.resolved_by)),
        Some((id.to_string(), 0.85, resolve_base_model::types::ResolvedBy::Import)));
}

pub(super) fn scoped_function(name: &str, file: &str, start: u32, end: u32) -> ::shared_model::Node {
    let mut n = python_decl(NodeKind::Function, name, file, start, name);
    n.end_line = end;
    n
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

// Fork import-resolver.ts:3751.
#[test]
fn zut_u3b_package_binding_blocks_submodule_mapping() {
    let ctx = project(&[("main.py", "from pkg import ledger\nledger.append(1)\n"),
        ("pkg/__init__.py", "ledger = object()\n"), ("pkg/ledger.py", "def append(x): pass\n")], vec![
        python_decl(NodeKind::Variable, "ledger", "pkg/__init__.py", 1, "ledger"),
        python_decl(NodeKind::Function, "append", "pkg/ledger.py", 1, "append")]);
    assert!(JsImportResolver::new().resolve_via_import(&python_call("main.py", "ledger.append", 2), &ctx).is_none());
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
