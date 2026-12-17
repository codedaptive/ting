//! `resolve_via_import` and the strategy's `admits`: what the driver asks of the import resolver.

use resolve_base_resolver::JsImportResolver;
use crate::fixtures::{decl, project};
use resolve_base_model::driver::ImportStrategy;
use resolve_base_model::test_support::uref;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::NodeKind;
use ::shared_model::ReferenceKind;

fn calls(name: &str) -> resolve_base_model::types::UnresolvedRef {
    uref(
        "caller",
        name,
        ReferenceKind::Edge(EdgeKind::Calls),
        "use.ts",
        Language::Typescript,
        3,
    )
}

fn imports(name: &str) -> resolve_base_model::types::UnresolvedRef {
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
fn class_namespace_and_named_bindings_resolve_to_project_declarations() {
    let missing = project(&[], vec![]);
    assert!(JsImportResolver::new().resolve_via_import(&calls("f"), &missing).is_none());
    let class = decl(NodeKind::Class, "Foo", "a.ts", 1, true);
    let mut method = decl(NodeKind::Method, "make", "a.ts", 2, false);
    method.qualified_name = "Foo::make".into();
    let ctx = project(&[
        ("a.ts", "export class Foo {\n static make() {}\n}\nexport function f() {}"),
        ("use.ts", "import { Foo, f } from './a';\nimport * as util from './a';\nimport { g } from 'lodash';"),
    ], vec![class, method, decl(NodeKind::Function, "f", "a.ts", 4, true)]);
    let resolver = JsImportResolver::new();
    for (reference, target) in [
        (calls("Foo.make"), Some("make@a.ts:2")),
        (calls("util.f"), Some("f@a.ts:4")),
        (imports("f"), Some("f@a.ts:4")),
        (imports("g"), None),
    ] {
        let found = ImportStrategy::resolve_via_import(&resolver, &reference, &ctx);
        assert_eq!(found.map(|r| (r.target_node_id, r.confidence)), target.map(|id| (id.to_string(), 0.9)), "{}", reference.reference_name);
    }
}

// Edge kind is not asserted here; rit_gap4_fork_fixture_call_edges and rit_gap5_fork_fixture_call_edge pin the end-to-end edges.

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
fn zut_admits_a_path_import_a_name_the_file_imports_and_a_member_of_one() {
    let ctx = project(&[("use.ts", "import { f as local } from './a';\n")], vec![]);
    let resolver = JsImportResolver::new();
    assert!(resolver.admits(&imports("./gone"), &ctx));
    assert!(resolver.admits(&calls("local"), &ctx));
    assert!(resolver.admits(&calls("local.member"), &ctx));
    assert!(!resolver.admits(&calls("localish"), &ctx));
    assert!(!resolver.admits(&calls("stranger"), &ctx));
}

mod default_members;
