// codechi:test zit
//! `exported_by_name`: exported declarations, then local export clauses and CommonJS assignments.

use super::exported_by_name::exported_by_name;
use super::test_fixture::{decl, member, project, python_decl};
use ::shared::NodeKind;

macro_rules! namesake_case {
    ($test:ident, $source:expr, $nodes:expr, $name:expr, $expected:expr) => {
        #[test]
        fn $test() {
            let ctx = project(&[("m.ts", $source)], $nodes);
            assert_eq!(exported_by_name("m.ts", $name, &ctx).map(|n| n.id), Some($expected.into()), "{}", stringify!($test));
        }
    };
}

// fork import-object-member-namesake.test.ts:52 'links the exported function when an exported object with that method comes first'
namesake_case!(namesake_object_first,
    "export interface Driver { f(id: string): string; }\nexport const d: Driver = {\n  f(id) { return '#' + id; },\n};\nlet driver: Driver = d;\nexport function f(id: string): string { return driver.f(id); }\n",
    vec![decl(NodeKind::Constant, "d", "m.ts", 2, true), member(NodeKind::Function, "d", "f", "m.ts", 3, true), decl(NodeKind::Function, "f", "m.ts", 6, true)], "f", "f@m.ts:6");
// fork import-object-member-namesake.test.ts:66 'links the exported function when the object comes after it'
namesake_case!(namesake_function_first,
    "export function f(): string { return '#'; }\nexport const d = {\n  f() { return f(); },\n};\n",
    vec![decl(NodeKind::Function, "f", "m.ts", 1, true), decl(NodeKind::Constant, "d", "m.ts", 2, true), member(NodeKind::Function, "d", "f", "m.ts", 3, true)], "f", "f@m.ts:1");
// fork import-object-member-namesake.test.ts:78 'links what a local export clause names'
#[test]
fn namesake_clause() {
    let ctx = project(&[("m.ts", "export const d = { f() {} };\nfunction f() {}\nfunction impl() {}\nexport { f, impl as g };\n")],
        vec![decl(NodeKind::Constant, "d", "m.ts", 1, true), member(NodeKind::Function, "d", "f", "m.ts", 1, true), decl(NodeKind::Function, "f", "m.ts", 2, false), decl(NodeKind::Function, "impl", "m.ts", 3, false)]);
    for (name, expected) in [("f", "f@m.ts:2"), ("g", "impl@m.ts:3")] {
        assert_eq!(exported_by_name("m.ts", name, &ctx).map(|n| n.id).as_deref(), Some(expected), "row {name}");
    }
}

#[test]
fn zut_python_docstring_export_clause_aliases_as_the_fork_reads_it() {
    let ctx = project(
        &[("mod.py", "\"\"\"\nexport { real as phantom };\n\"\"\"\n\n\ndef real():\n    return 1\n")],
        vec![python_decl(NodeKind::Function, "real", "mod.py", 6, "real")],
    );
    assert_eq!(exported_by_name("mod.py", "phantom", &ctx).map(|n| n.id), Some("real@mod.py:6".into()));
}

#[test]
#[ignore = "fork-faithful, disputed: fork 4fdda779 import-resolver.ts:377-395 and alias-binding.ts:115 gives real; correct answer"]
fn zut_correct_python_docstring_export_clause_binds_nothing() {
    let ctx = project(
        &[("mod.py", "\"\"\"\nexport { real as phantom };\n\"\"\"\n\n\ndef real():\n    return 1\n")],
        vec![python_decl(NodeKind::Function, "real", "mod.py", 6, "real")],
    );
    assert_eq!(exported_by_name("mod.py", "phantom", &ctx), None);
}

#[test]
fn zut_an_exported_declaration_is_found_by_name_and_an_unexported_one_is_not() {
    let nodes = vec![
        decl(NodeKind::Function, "shown", "a.ts", 1, true),
        decl(NodeKind::Function, "hidden", "a.ts", 2, false),
    ];
    let ctx = project(
        &[("a.ts", "export function shown() {}\nfunction hidden() {}\n")],
        nodes,
    );
    assert_eq!(
        exported_by_name("a.ts", "shown", &ctx).map(|n| n.name),
        Some("shown".into())
    );
    assert_eq!(exported_by_name("a.ts", "hidden", &ctx), None);
}

#[test]
fn zut_a_local_export_clause_binds_a_renamed_name_to_its_declaration() {
    let nodes = vec![decl(NodeKind::Function, "realImpl", "a.ts", 1, false)];
    let ctx = project(
        &[(
            "a.ts",
            "function realImpl() {}\nexport { realImpl as alias };\n",
        )],
        nodes,
    );
    assert_eq!(
        exported_by_name("a.ts", "alias", &ctx).map(|n| n.name),
        Some("realImpl".into())
    );
}

#[test]
fn zut_parity_alias_prefers_module_function_over_earlier_method() {
    let mut method = decl(NodeKind::Method, "impl", "lib.js", 2, false);
    method.qualified_name = "Box.impl".into();
    let function = decl(NodeKind::Function, "impl", "lib.js", 4, false);
    let ctx = project(
        &[("lib.js", "class Box {\n  impl() {}\n}\nfunction impl() {}\nexport { impl as alias, Box };\n")],
        vec![method, function],
    );
    assert_eq!(exported_by_name("lib.js", "alias", &ctx).map(|n| n.id), Some("impl@lib.js:4".into()));
}

#[test]
fn zut_a_commonjs_assignment_binds_its_name() {
    let nodes = vec![decl(NodeKind::Function, "setCharset", "a.js", 1, false)];
    let ctx = project(
        &[(
            "a.js",
            "function setCharset() {}\nexports.charset = setCharset;\n",
        )],
        nodes,
    );
    assert_eq!(
        exported_by_name("a.js", "charset", &ctx).map(|n| n.name),
        Some("setCharset".into())
    );
}

#[test]
fn zut_an_alias_whose_declaration_is_missing_binds_nothing() {
    let ctx = project(&[("a.ts", "export { ghost as spirit };\n")], vec![]);
    assert_eq!(exported_by_name("a.ts", "spirit", &ctx), None);
}
