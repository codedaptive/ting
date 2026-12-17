// codechi:test rit
//! `is_unexported_module_binding`: a top-level ES-module binding its module does not export.

use super::is_unexported_module_binding::is_unexported_module_binding;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

const IMPORT: &str = "import a from 'b';\n";

/// Fork name-matcher.ts:2144-2203: the export-list scans (:2169-2189) and the line checks (:2195-2202).
#[test]
fn unexported_module_bindings() {
    // (label, file, text after the import line, qualified name, exported flag, line, expected)
    let rows: [(&str, &str, &str, &str, bool, u32, bool); 14] = [
        ("`class X {}` unexported", "m.ts", "class X {}\n", "X", false, 2, true),
        ("`export class X`", "m.ts", "export class X {}\n", "X", false, 2, false),
        ("the node's own export flag", "m.ts", "class X {}\n", "X", true, 2, false),
        ("listed in `export { X }`", "m.ts", "class X {}\nexport { X };\n", "X", false, 2, false),
        ("listed as `export { X as Y }`", "m.ts", "class X {}\nexport { type X as Y };\n", "X", false, 2, false),
        ("`export default X`", "m.ts", "class X {}\nexport default X;\n", "X", false, 2, false),
        ("a `return { X }` shorthand", "m.ts", "class X {}\nfunction use() { return { X } }\n", "X", false, 2, false),
        ("an `export default { X }` shorthand", "m.ts", "class X {}\nexport default { make: X };\n", "X", false, 2, false),
        ("a `::`-qualified node", "m.ts", "class X {}\n", "Outer::X", false, 2, false),
        ("a `.d.ts` file", "m.d.ts", "declare class X {}\n", "X", false, 2, false),
        ("`globalThis.X = class X`", "m.ts", "globalThis.X = class X {};\n", "X", false, 2, false),
        ("a CommonJS file", "m.js", "class X {}\nmodule.exports = X;\n", "X", false, 2, false),
        ("a `declare global` file", "m.ts", "declare global {}\nclass X {}\n", "X", false, 3, false),
        ("an export list naming another name", "m.ts", "class X {}\nexport { Y };\n", "X", false, 2, true),
    ];
    for (label, file, rest, qualified, exported, line, expected) in rows {
        let mut ctx = MemoryContext::default();
        ctx.add_file(file, &format!("{IMPORT}{rest}"));
        let mut x = node("x", NodeKind::Class, "X", qualified, file, Language::Typescript, line);
        x.is_exported = Some(exported);
        assert_eq!(is_unexported_module_binding(&x, &ctx, &ExactNameMemo::default()), expected, "{label}");
    }
}

/// Fork :2194: a classic script (no import, no export) is exempt.
#[test]
fn a_classic_script_binding_is_not_unexported() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("m.js", "class X {}\n");
    let x = node("x", NodeKind::Class, "X", "X", "m.js", Language::Javascript, 1);
    assert!(!is_unexported_module_binding(&x, &ctx, &ExactNameMemo::default()));
}
