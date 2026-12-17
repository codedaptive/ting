// codechi:test rit
//! `is_cross_file_reachable`: whether a reference's file can name the chosen candidate.

use super::is_cross_file_reachable::is_cross_file_reachable;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

const SEALED: &str = "import x from 'y';\nfunction f() {}\n";

/// Fork name-matcher.ts:2122-2142: the JSON require (:2135-2136), the same file, a file outside the ESM family, and
/// the sealed-module and unexported-binding rules.
#[test]
fn cross_file_reachability() {
    // (label, candidate file, its text, language, kind, signature, reference kind, reference file, expected)
    let rows: [(&str, &str, &str, Language, NodeKind, Option<&str>, EdgeKind, &str, bool); 11] = [
        ("a called JSON require", "use.js", "", Language::Javascript, NodeKind::Variable,
            Some("= require('./data.json')"), EdgeKind::Calls, "use.js", false),
        ("a called JSON require, double quotes", "use.ts", "", Language::Typescript, NodeKind::Constant,
            Some("= require(\"./data.json\");"), EdgeKind::Calls, "use.ts", false),
        ("a JSON require named, not called", "use.js", "", Language::Javascript, NodeKind::Variable,
            Some("= require('./data.json')"), EdgeKind::References, "use.js", true),
        ("a called require of code", "use.js", "", Language::Javascript, NodeKind::Variable,
            Some("= require('./data')"), EdgeKind::Calls, "use.js", true),
        ("mismatched quotes", "use.js", "", Language::Javascript, NodeKind::Variable,
            Some("= require('./data.json\")"), EdgeKind::Calls, "use.js", true),
        ("a sealed module from another file", "m.ts", SEALED, Language::Typescript, NodeKind::Function,
            None, EdgeKind::Calls, "use.ts", false),
        ("a sealed module from its own file", "m.ts", SEALED, Language::Typescript, NodeKind::Function,
            None, EdgeKind::Calls, "m.ts", true),
        ("a CommonJS file", "m.js", "import x from 'y';\nfunction f() {}\nmodule.exports = { f };\n",
            Language::Javascript, NodeKind::Function, None, EdgeKind::Calls, "use.js", true),
        ("outside the ESM family", "m.py", SEALED, Language::Python, NodeKind::Function,
            None, EdgeKind::Calls, "use.py", true),
        ("an unexported binding of a module that exports", "m.ts",
            "import x from 'y';\nfunction f() {}\nexport const g = 1;\n", Language::Typescript, NodeKind::Function,
            None, EdgeKind::Calls, "use.ts", false),
        ("a listed binding of a module that exports", "m.ts",
            "import x from 'y';\nfunction f() {}\nexport { f };\n", Language::Typescript, NodeKind::Function,
            None, EdgeKind::Calls, "use.ts", true),
    ];
    for (label, file, text, language, kind, signature, ref_kind, ref_file, expected) in rows {
        let mut ctx = MemoryContext::default();
        ctx.add_file(file, text);
        let mut f = node("f", kind, "f", "f", file, language, 2);
        f.signature = signature.map(Into::into);
        ctx.add_node(f.clone());
        let r = uref("caller", "f", ref_kind.into(), ref_file, language, 9);
        assert_eq!(is_cross_file_reachable(&f, &r, &ctx, &ExactNameMemo::default()), expected, "{label}");
    }
}
