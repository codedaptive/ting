use super::submodules::{scoped_function, assert_module_member};
use super::*;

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

#[test]
fn module_calls_use_the_exported_path_and_ignore_unrelated_namesakes() {
    for (source, call, line) in [
        ("import pkg.mod\npkg.mod.func()", "pkg.mod.func", 2),
        ("from pkg import mod as alias\nalias.func()", "alias.func", 2),
        ("def run():\n    import pkg.mod as local\n    local.func()", "local.func", 3),
        ("from pkg import mod\ndef run():\n    mod.func()", "mod.func", 3),
    ] {
        let mut nodes = vec![
            python_decl(NodeKind::Function, "func", "pkg/mod.py", 1, "func"),
            python_decl(NodeKind::Function, "func", "pkg/alias.py", 1, "func"),
            python_decl(NodeKind::Function, "func", "other.py", 1, "func"),
        ];
        if line == 3 {
            nodes.push(scoped_function("run", "main.py", if source.starts_with("def") { 1 } else { 2 }, 3));
        }
        let ctx = project(&[
            ("main.py", source), ("pkg/__init__.py", ""), ("pkg/mod.py", "def func(): pass"),
            ("pkg/alias.py", "def func(): pass"), ("other.py", "def func(): pass"),
        ], nodes);
        assert_module_member(&ctx, &python_call("main.py", call, line), "func@pkg/mod.py:1");
    }
}
