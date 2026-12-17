// codechi:test zit
//! Python module-level exports.

use super::exported_nodes::exported_nodes;
use super::test_fixture::{decl, member, project, python_decl};
use ::shared::NodeKind;

// fork import-object-member-namesake.test.ts:52 'links the exported function when an exported object with that method comes first'
#[test]
fn zut_js_exported_nodes_exclude_object_members() {
    let ctx = project(
        &[("m.ts", "export const d = { f() {} };\nexport function f() {}\n")],
        vec![decl(NodeKind::Constant, "d", "m.ts", 1, true), member(NodeKind::Function, "d", "f", "m.ts", 1, true), decl(NodeKind::Function, "f", "m.ts", 2, true)],
    );
    let names: Vec<_> = exported_nodes("m.ts", &ctx).into_iter().map(|n| n.name).collect();
    assert_eq!(names, ["d", "f"]);
}

#[test]
fn zut_python_chase_exported_nodes_include_only_top_level_declarations() {
    let ctx = project(
        &[("pkg/mod.py", ""), ("pkg/mod.ts", "")],
        vec![
            python_decl(NodeKind::Function, "f", "pkg/mod.py", 1, "f"),
            python_decl(NodeKind::Class, "C", "pkg/mod.py", 2, "C"),
            python_decl(NodeKind::Variable, "v", "pkg/mod.py", 3, "v"),
            python_decl(NodeKind::Constant, "K", "pkg/mod.py", 4, "K"),
            python_decl(NodeKind::Function, "inner", "pkg/mod.py", 5, "outer::inner"),
            python_decl(NodeKind::Method, "m", "pkg/mod.py", 6, "C::m"),
            decl(NodeKind::Function, "unflagged", "pkg/mod.ts", 1, false),
            decl(NodeKind::Function, "flagged", "pkg/mod.ts", 2, true),
        ],
    );
    let names: Vec<_> = exported_nodes("pkg/mod.py", &ctx)
        .into_iter()
        .map(|n| n.name)
        .collect();
    assert_eq!(names, ["f", "C", "v", "K"]);
    let names: Vec<_> = exported_nodes("pkg/mod.ts", &ctx)
        .into_iter()
        .map(|n| n.name)
        .collect();
    assert_eq!(names, ["flagged"]);
}
