use super::*;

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
fn star_reexports_use_literal_all_and_otherwise_only_public_names() {
    for (header, hidden, private) in [("__all__ = ['shown', '_private']", false, true), ("", true, false)] {
        let source = format!("{header}\ndef shown(): pass\ndef hidden(): pass\ndef _private(): pass");
        let ctx = project(
            &[
                ("main.py", "from pkg import shown, hidden, _private\nshown()\nhidden()\n_private()"),
                ("pkg/__init__.py", "from .more import *\n"),
                ("pkg/more.py", &source),
            ],
            ["shown", "hidden", "_private"].into_iter().zip(2..)
                .map(|(name, line)| python_decl(NodeKind::Function, name, "pkg/more.py", line, name)).collect(),
        );
        let resolver = JsImportResolver::new();
        for (name, line, visible) in [("shown", 2, true), ("hidden", 3, hidden), ("_private", 4, private)] {
            let got = resolver.resolve_via_import(&python_call("main.py", name, line), &ctx);
            assert_eq!(got.map(|r| r.target_node_id), visible.then(|| format!("{name}@pkg/more.py:{line}")), "{header} {name}");
        }
    }
}
