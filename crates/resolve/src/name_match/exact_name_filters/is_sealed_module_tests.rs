// codechi:test rit
//! `is_sealed_module`: a JS/TS module with an import and no export of any form.

use super::is_sealed_module::is_sealed_module;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

/// Fork name-matcher.ts:1961-2015 with HAS_IMPORT_STATEMENT :1936, HAS_ESM_EXPORT :1950 and HAS_CJS_EXPORT :1951.
#[test]
fn sealed_modules() {
    let rows: [(&str, Language, &str, bool, bool); 10] = [
        ("an import and no export", Language::Typescript, "import x from 'y';\nfunction f() {}\n", false, true),
        ("an `export` statement", Language::Typescript, "import x from 'y';\nfunction f() {}\nexport { f };\n", false, false),
        ("`module.exports`", Language::Javascript, "import x from 'y';\nfunction f() {}\nmodule.exports = f;\n", false, false),
        ("`exports.x`", Language::Javascript, "import x from 'y';\nfunction f() {}\nexports.f = f;\n", false, false),
        ("no import", Language::Typescript, "function f() {}\n", false, false),
        ("`declare global`", Language::Typescript, "import x from 'y';\ndeclare global {\n  function f(): void\n}\n", false, false),
        ("an import only in a comment", Language::Typescript, "// import x from 'y';\nfunction f() {}\n", false, false),
        ("a dynamic `import(`", Language::Javascript, "const m = import('y');\nfunction f() {}\n", false, false),
        ("a node of the file exported", Language::Typescript, "import x from 'y';\nfunction f() {}\n", true, false),
        ("a language outside the ESM family", Language::Python, "import x from 'y';\nfunction f() {}\n", false, false),
    ];
    for (label, language, source, exported, expected) in rows {
        let mut ctx = MemoryContext::default();
        ctx.add_file("m.ts", source);
        let mut f = node("f", NodeKind::Function, "f", "f", "m.ts", language, 2);
        f.is_exported = Some(exported);
        ctx.add_node(f.clone());
        assert_eq!(is_sealed_module(&f, &ctx, &ExactNameMemo::default()), expected, "{label}");
    }
}
