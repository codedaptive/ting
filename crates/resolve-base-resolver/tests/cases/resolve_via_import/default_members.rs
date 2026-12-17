use super::*;

#[test]
fn zut_a_member_read_through_a_default_binding_is_what_the_module_exports_under_that_name() {
    // The fork's throughDefault step, import-resolver.ts:3433-3438, 3488, 3499 at 4fdda779.
    let express = [
        ("index.js", "module.exports = require('./lib/express');\n"),
        ("lib/express.js", "var Router = require('router');\nexports = module.exports = createApplication;\nfunction createApplication() { return {}; }\nexports.Router = Router;\n"),
        ("examples/api.js", "var express = require('..');\nvar apiv1 = express.Router();\n"),
    ];
    let express_nodes = || {
        vec![
            decl(NodeKind::Variable, "Router", "lib/express.js", 1, false),
            decl(NodeKind::Function, "createApplication", "lib/express.js", 3, false),
        ]
    };
    let guessed = [
        ("lib.ts", "export function first() {}\nexport function other() {}\n"),
        ("use.ts", "import lib from './lib';\nlib.other();\nlib.missing();\n"),
    ];
    let guessed_nodes = || {
        vec![
            decl(NodeKind::Function, "first", "lib.ts", 1, true),
            decl(NodeKind::Function, "other", "lib.ts", 2, true),
        ]
    };
    // (label, files, nodes, source file, language, reference, expected target)
    let rows: [(&str, &[(&str, &str)], Vec<::shared_model::Node>, &str, Language, &str, Option<&str>); 3] = [
        ("a forwarded module's exports.Router", &express, express_nodes(), "examples/api.js", Language::Javascript, "express.Router", Some("Router@lib/express.js:1")),
        ("the guessed default's module exports the member", &guessed, guessed_nodes(), "use.ts", Language::Typescript, "lib.other", Some("other@lib.ts:2")),
        ("the guessed default's module exports no such member", &guessed, guessed_nodes(), "use.ts", Language::Typescript, "lib.missing", None),
    ];
    let mut failures = Vec::new();
    for (label, files, nodes, source, language, name, expected) in rows {
        let ctx = project(files, nodes);
        let reference = uref(source, name, ReferenceKind::Edge(EdgeKind::Calls), source, language, 2);
        let got = JsImportResolver::new().resolve_via_import(&reference, &ctx).map(|r| r.target_node_id);
        if got.as_deref() != expected {
            failures.push(format!("{label}: got {got:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
