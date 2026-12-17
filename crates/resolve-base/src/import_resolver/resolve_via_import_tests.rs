// codechi:test rit
//! `resolve_via_import` and the strategy's `admits`: what the driver asks of the import resolver.

use super::js_import_resolver::JsImportResolver;
use super::test_fixture::{decl, project};
use crate::driver::ImportStrategy;
use crate::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

fn calls(name: &str) -> crate::types::UnresolvedRef {
    uref(
        "caller",
        name,
        ReferenceKind::Edge(EdgeKind::Calls),
        "use.ts",
        Language::Typescript,
        3,
    )
}

fn imports(name: &str) -> crate::types::UnresolvedRef {
    uref(
        "use.ts",
        name,
        ReferenceKind::Edge(EdgeKind::Imports),
        "use.ts",
        Language::Typescript,
        1,
    )
}

#[test]
fn zut_a_static_member_of_a_named_class_import_resolves_to_the_member() {
    let mut class = decl(NodeKind::Class, "Foo", "a.ts", 1, true);
    class.qualified_name = "Foo".into();
    let mut method = decl(NodeKind::Method, "make", "a.ts", 2, false);
    method.qualified_name = "Foo::make".into();
    let ctx = project(
        &[
            ("a.ts", "export class Foo {}\n"),
            ("use.ts", "import { Foo } from './a';\nFoo.make();\n"),
        ],
        vec![class, method],
    );
    let found =
        ImportStrategy::resolve_via_import(&JsImportResolver::new(), &calls("Foo.make"), &ctx)
            .unwrap();
    assert_eq!(found.target_node_id, "make@a.ts:2");
    assert_eq!(found.confidence, 0.9);
}

#[test]
fn zut_a_member_of_a_namespace_import_is_an_export_of_the_module() {
    let ctx = project(
        &[
            ("util.ts", "export function helper() {}\n"),
            ("use.ts", "import * as util from './util';\n"),
        ],
        vec![decl(NodeKind::Function, "helper", "util.ts", 1, true)],
    );
    let found =
        ImportStrategy::resolve_via_import(&JsImportResolver::new(), &calls("util.helper"), &ctx)
            .unwrap();
    assert_eq!(found.target_node_id, "helper@util.ts:1");
}

#[test]
fn zut_a_named_import_binding_resolves_to_the_export_and_a_package_to_nothing() {
    let ctx = project(
        &[
            ("a.ts", "export function f() {}\n"),
            (
                "use.ts",
                "import { f } from './a';\nimport { g } from 'lodash';\n",
            ),
        ],
        vec![decl(NodeKind::Function, "f", "a.ts", 1, true)],
    );
    let resolver = JsImportResolver::new();
    assert!(ImportStrategy::resolve_via_import(&resolver, &imports("f"), &ctx).is_some());
    assert!(ImportStrategy::resolve_via_import(&resolver, &imports("g"), &ctx).is_none());
}

#[test]
fn zut_a_python_file_without_an_import_resolves_nothing() {
    let ctx = project(&[("a.py", "")], vec![]);
    let r = uref(
        "c",
        "x",
        ReferenceKind::Edge(EdgeKind::Calls),
        "a.py",
        Language::Python,
        1,
    );
    assert!(ImportStrategy::resolve_via_import(&JsImportResolver::new(), &r, &ctx).is_none());
}

#[test]
fn zut_an_unreadable_file_resolves_nothing() {
    let ctx = project(&[], vec![]);
    assert!(
        ImportStrategy::resolve_via_import(&JsImportResolver::new(), &calls("f"), &ctx).is_none()
    );
}

// Edge kind is not asserted here; rit_gap4_fork_fixture_call_edges and rit_gap5_fork_fixture_call_edge pin the end-to-end edges.

#[test]
fn zut_commonjs_default_selects_named_function_over_exported_neighbour() {
    // Checks default selection; import-resolver.ts:377-395, 4316-4345 at fork 4fdda779.
    // The flagged neighbour is hypothetical: the fork's gap4 fixture does not flag exports.helper.
    let ctx = project(
        &[
            ("lib.js", "exports.helper = function helper() {};\nfunction main() {}\nmodule.exports = main;\n"),
            ("use.mjs", "import main from './lib.js';\nmain();\n"),
        ],
        vec![
            decl(NodeKind::Function, "helper", "lib.js", 1, true),
            decl(NodeKind::Function, "main", "lib.js", 2, false),
        ],
    );
    let reference = uref("use.mjs", "main", ReferenceKind::Edge(EdgeKind::Calls), "use.mjs", Language::Javascript, 2);
    let resolved = JsImportResolver::new().resolve_via_import(&reference, &ctx);
    assert_eq!(resolved.map(|r| r.target_node_id), Some("main@lib.js:2".into()));
}

#[test]
fn zut_missing_commonjs_forward_resolves_no_target() {
    // Checks a missing forward; import-resolver.ts:377-395, 4316-4345 at fork 4fdda779.
    // Pins the fork's absent fwd() edge only.
    let ctx = project(
        &[
            ("fwd.js", "exports.guess = function guess() {};\nmodule.exports = require('./missing');\n"),
            ("use.mjs", "import fwd from './fwd.js';\nfwd();\n"),
        ],
        vec![],
    );
    let reference = uref("use.mjs", "fwd", ReferenceKind::Edge(EdgeKind::Calls), "use.mjs", Language::Javascript, 2);
    assert!(JsImportResolver::new().resolve_via_import(&reference, &ctx).is_none());
}

#[test]
fn zut_namespace_member_resolves_through_commonjs_forward() {
    // Checks namespace forwarding; import-resolver.ts:377-395, 4316-4345 at fork 4fdda779.
    let ctx = project(
        &[
            ("nsfwd.js", "module.exports = require('./real');\n"),
            ("real.js", "function foo() {}\nmodule.exports = { foo };\n"),
            ("use.mjs", "import * as ns from './nsfwd.js';\nns.foo();\n"),
        ],
        vec![decl(NodeKind::Function, "foo", "real.js", 1, false)],
    );
    let reference = uref("use.mjs", "ns.foo", ReferenceKind::Edge(EdgeKind::Calls), "use.mjs", Language::Javascript, 2);
    let resolved = JsImportResolver::new().resolve_via_import(&reference, &ctx);
    assert_eq!(resolved.map(|r| r.target_node_id), Some("foo@real.js:1".into()));
}

#[test]
fn zut_export_alias_selects_module_function_over_prior_method() {
    // Checks alias binding; import-resolver.ts:377-395, 4316-4345 at fork 4fdda779.
    // Taking the first node named impl would return the method, which is inserted first; module_bindings_first puts the module function ahead.
    let mut method = decl(NodeKind::Method, "impl", "lib.js", 2, false);
    method.qualified_name = "Box::impl".into();
    let mut function = decl(NodeKind::Function, "impl", "lib.js", 4, false);
    function.qualified_name = "impl".into();
    let ctx = project(
        &[
            ("lib.js", "class Box {\n  impl() {}\n}\nfunction impl() {}\nexport { impl as alias, Box };\n"),
            ("use.js", "import { alias } from './lib.js';\nalias();\n"),
        ],
        vec![method, function],
    );
    let reference = uref("use.js", "alias", ReferenceKind::Edge(EdgeKind::Calls), "use.js", Language::Javascript, 2);
    let resolved = JsImportResolver::new().resolve_via_import(&reference, &ctx);
    assert_eq!(resolved.map(|r| r.target_node_id), Some("impl@lib.js:4".into()));
}

#[test]
fn zut_admits_a_path_import_a_name_the_file_imports_and_a_member_of_one() {
    let ctx = project(&[("use.ts", "import { f as local } from './a';\n")], vec![]);
    let resolver = JsImportResolver::new();
    assert!(resolver.admits(&imports("./gone"), &ctx));
    assert!(resolver.admits(&calls("local"), &ctx));
    assert!(resolver.admits(&calls("local.member"), &ctx));
    assert!(!resolver.admits(&calls("localish"), &ctx));
    assert!(!resolver.admits(&calls("stranger"), &ctx));
}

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
    let rows: [(&str, &[(&str, &str)], Vec<::shared::Node>, &str, Language, &str, Option<&str>); 3] = [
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
