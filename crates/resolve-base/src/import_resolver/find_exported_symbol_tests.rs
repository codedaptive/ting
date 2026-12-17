// codechi:test zit
//! `find_exported_symbol`: direct exports, default exports (ES and CommonJS) and re-export chains.

use std::collections::HashSet;

use super::export_want::ExportWant;
use super::js_import_resolver::JsImportResolver;
use super::reexport_max_depth::REEXPORT_MAX_DEPTH;
use super::test_fixture::{decl, member, project};
use crate::context::MemoryContext;
use ::shared::Language;
use ::shared::NodeKind;

fn want(name: &str) -> ExportWant {
    ExportWant {
        is_default: false,
        is_namespace: false,
        exported_name: name.into(),
        member_name: None,
    }
}

fn default_want() -> ExportWant {
    ExportWant {
        is_default: true,
        is_namespace: false,
        exported_name: "default".into(),
        member_name: None,
    }
}

fn find(ctx: &MemoryContext, file: &str, w: &ExportWant) -> Option<String> {
    let resolver = JsImportResolver::new();
    resolver
        .find_exported_symbol(ctx, file, w, Language::Typescript, &mut HashSet::new(), 0)
        .map(|n| format!("{}@{}", n.name, n.file_path))
}

macro_rules! member_case {
    ($test:ident, $files:expr, $nodes:expr, $file:expr, $want:expr, $expected:expr) => {
        #[test]
        fn $test() {
            let ctx = project($files, $nodes);
            let resolver = JsImportResolver::new();
            let actual = resolver.find_exported_symbol(&ctx, $file, &$want, Language::Typescript, &mut HashSet::new(), 0)
                .map(|n| format!("{}:{}:{}", n.file_path, n.qualified_name, n.start_line));
            assert_eq!(actual.as_deref(), Some($expected), "{}", stringify!($test));
        }
    };
}

// fork import-object-member-namesake.test.ts:92 'follows a re-export past an exported object with that method'
member_case!(member_reexport, &[("m.ts", "export const d = { f() {} };\nexport { f } from './other';\n"), ("other.ts", "export function f() {}\n")],
    vec![decl(NodeKind::Constant, "d", "m.ts", 1, true), member(NodeKind::Function, "d", "f", "m.ts", 1, true), decl(NodeKind::Function, "f", "other.ts", 1, true)], "m.ts", want("f"), "other.ts:f:1");
// fork import-object-member-namesake.test.ts:104 'links a method the module exports by destructuring its object'
member_case!(member_destructured, &[("m.ts", "export const d = { f() {} };\nexport const { f } = d;\n")],
    vec![decl(NodeKind::Constant, "d", "m.ts", 1, true), member(NodeKind::Function, "d", "f", "m.ts", 1, true)], "m.ts", want("f"), "m.ts:d::f:1");

// fork import-object-member-namesake.test.ts:116 'links destructuring exports however their pattern, annotation and object are written'
#[test]
fn member_pattern() {
    let ctx = project(&[
        ("m.ts", "export const d = { f() {}, g() {}, h() {}, k() {}, inner: { b: 1 } };\nexport const { f }: { f: () => void } = d;\nexport const {\n  g, // the g\n  inner: { b },\n  h = make(1, 2),\n} = d;\nexport const { k } = d as typeof d;\nfunction make(a: number, b: number) { return () => a + b; }\n"),
        ("n.ts", "export const e = { p() {}, q() {}, r() {} };\nexport const { p, q }: { p: () => void; q: () => void } = e;\nexport const { r = '}' } = (e);\n")],
        vec![decl(NodeKind::Constant, "d", "m.ts", 1, true), member(NodeKind::Function, "d", "f", "m.ts", 1, true), member(NodeKind::Function, "d", "g", "m.ts", 1, true), member(NodeKind::Function, "d", "h", "m.ts", 1, true), member(NodeKind::Function, "d", "k", "m.ts", 1, true), decl(NodeKind::Constant, "e", "n.ts", 1, true), member(NodeKind::Function, "e", "p", "n.ts", 1, true), member(NodeKind::Function, "e", "q", "n.ts", 1, true), member(NodeKind::Function, "e", "r", "n.ts", 1, true)]);
    let rows = [
        ("m.ts", "f", "m.ts:d::f:1"),
        ("m.ts", "g", "m.ts:d::g:1"),
        ("m.ts", "h", "m.ts:d::h:1"),
        ("m.ts", "k", "m.ts:d::k:1"),
        ("n.ts", "p", "n.ts:e::p:1"),
        ("n.ts", "q", "n.ts:e::q:1"),
        ("n.ts", "r", "n.ts:e::r:1"),
    ];
    for (file, name, expected) in rows {
        let actual = JsImportResolver::new()
            .find_exported_symbol(&ctx, file, &want(name), Language::Typescript, &mut HashSet::new(), 0)
            .map(|n| format!("{}:{}:{}", n.file_path, n.qualified_name, n.start_line));
        assert_eq!(actual.as_deref(), Some(expected), "row {file} {name}");
    }
}

// fork import-object-member-namesake.test.ts:143 'links a method pulled out of an object and exported by a clause, a default or module.exports'
member_case!(member_pulled_from_object_beside_namesake_type, &[("m.ts", "export type Api = { f(): void };\nexport const Api = { f() {} };\nexport const { f } = Api;\n")],
    vec![decl(NodeKind::TypeAlias, "Api", "m.ts", 1, true), decl(NodeKind::Constant, "Api", "m.ts", 2, true), member(NodeKind::Function, "Api", "f", "m.ts", 2, true)], "m.ts", want("f"), "m.ts:Api::f:2");
// fork import-object-member-namesake.test.ts:143 'links a method pulled out of an object and exported by a clause, a default or module.exports'
member_case!(member_pulled_and_exported_by_clause, &[("n.ts", "const d = { g() {}, h() {} };\nconst { g, h } = d;\nexport { g, h as hh };\n")],
    vec![decl(NodeKind::Constant, "d", "n.ts", 1, false), member(NodeKind::Function, "d", "g", "n.ts", 1, false), member(NodeKind::Function, "d", "h", "n.ts", 1, false)], "n.ts", want("g"), "n.ts:d::g:1");
// fork import-object-member-namesake.test.ts:143 'links a method pulled out of an object and exported by a clause, a default or module.exports'
member_case!(member_pulled_and_exported_by_clause_alias, &[("n.ts", "const d = { g() {}, h() {} };\nconst { g, h } = d;\nexport { g, h as hh };\n")],
    vec![decl(NodeKind::Constant, "d", "n.ts", 1, false), member(NodeKind::Function, "d", "g", "n.ts", 1, false), member(NodeKind::Function, "d", "h", "n.ts", 1, false)], "n.ts", want("hh"), "n.ts:d::h:1");
// fork import-object-member-namesake.test.ts:143 'links a method pulled out of an object and exported by a clause, a default or module.exports'
member_case!(member_pulled_and_exported_as_default, &[("o.ts", "const d = { k() {} };\nconst { k } = d;\nexport default k;\n")],
    vec![decl(NodeKind::Constant, "d", "o.ts", 1, false), member(NodeKind::Function, "d", "k", "o.ts", 1, false)], "o.ts", default_want(), "o.ts:d::k:1");
// fork import-object-member-namesake.test.ts:143 'links a method pulled out of an object and exported by a clause, a default or module.exports'
member_case!(member_pulled_and_assigned_to_module_exports, &[("p.js", "const o = { q() {} };\nconst { q } = o;\nmodule.exports = q;\n")],
    vec![decl(NodeKind::Constant, "o", "p.js", 1, false), member(NodeKind::Function, "o", "q", "p.js", 1, false)], "p.js", default_want(), "p.js:o::q:1");
// fork import-object-member-namesake.test.ts:222 'links what `module.exports = g` names, not an object's method declared first'
member_case!(member_namesake_loses_to_function_module_exports_names, &[("m.js", "const o = { g() { return 1; } };\nfunction g() { return o; }\nmodule.exports = g;\n")],
    vec![decl(NodeKind::Constant, "o", "m.js", 1, false), member(NodeKind::Function, "o", "g", "m.js", 1, false), decl(NodeKind::Function, "g", "m.js", 2, false)], "m.js", default_want(), "m.js:g:2");

// fork import-object-member-namesake.test.ts:184 'links a namespace import's member to the exported function, not the object's method'
member_case!(member_namespace_namesake, &[("m.ts", "export const d = { f() {} };\nexport function f() {}\n")],
    vec![decl(NodeKind::Constant, "d", "m.ts", 1, true), member(NodeKind::Function, "d", "f", "m.ts", 1, true), decl(NodeKind::Function, "f", "m.ts", 2, true)], "m.ts", ExportWant { is_default: false, is_namespace: true, exported_name: "m".into(), member_name: Some("f".into()) }, "m.ts:f:2");

#[test]
fn a_direct_export_is_found_and_the_answer_is_remembered() {
    let ctx = project(
        &[("a.ts", "export function f() {}\n")],
        vec![decl(NodeKind::Function, "f", "a.ts", 1, true)],
    );
    let resolver = JsImportResolver::new();
    let first = resolver.find_exported_symbol(
        &ctx,
        "a.ts",
        &want("f"),
        Language::Typescript,
        &mut HashSet::new(),
        0,
    );
    let again = resolver.find_exported_symbol(
        &ctx,
        "a.ts",
        &want("f"),
        Language::Typescript,
        &mut HashSet::new(),
        0,
    );
    assert_eq!(first.as_ref().map(|n| n.name.as_str()), Some("f"));
    assert_eq!(first, again);
    // One lookup, one entry: the second call was answered from the cache.
    assert_eq!(resolver.symbols.borrow().len(), 1);
}

#[test]
fn the_default_of_a_component_file_is_its_component() {
    let ctx = project(
        &[("ui/Button.svelte", "<button/>\n")],
        vec![decl(
            NodeKind::Component,
            "Button",
            "ui/Button.svelte",
            1,
            true,
        )],
    );
    assert_eq!(
        find(&ctx, "ui/Button.svelte", &default_want()).as_deref(),
        Some("Button@ui/Button.svelte")
    );
}

#[test]
fn a_commonjs_default_that_forwards_a_module_follows_it() {
    let ctx = project(
        &[
            ("index.js", "module.exports = require('./lib/express');\n"),
            ("lib/express.js", "module.exports = createApplication;\n"),
        ],
        vec![decl(
            NodeKind::Function,
            "createApplication",
            "lib/express.js",
            1,
            false,
        )],
    );
    assert_eq!(
        find(&ctx, "index.js", &default_want()).as_deref(),
        Some("createApplication@lib/express.js")
    );
}

#[test]
fn zut_parity_commonjs_name_beats_exported_function_guess() {
    let ctx = project(
        &[("lib.js", "exports.helper = function helper() {};\nfunction main() {}\nmodule.exports = main;\n")],
        vec![
            decl(NodeKind::Function, "helper", "lib.js", 1, true),
            decl(NodeKind::Function, "main", "lib.js", 2, false),
        ],
    );
    assert_eq!(find(&ctx, "lib.js", &default_want()).as_deref(), Some("main@lib.js"));
}

#[test]
fn zut_parity_unresolved_commonjs_forward_falls_back_to_guess() {
    let ctx = project(
        &[("fwd.js", "exports.guess = function guess() {};\nmodule.exports = require('./empty');\n"),
          ("empty.js", "const value = 1;\n")],
        vec![decl(NodeKind::Function, "guess", "fwd.js", 1, true)],
    );
    assert_eq!(find(&ctx, "fwd.js", &default_want()).as_deref(), Some("guess@fwd.js"));
}

#[test]
fn zut_parity_unresolved_commonjs_forward_without_guess_returns_none() {
    let ctx = project(
        &[("fwd.js", "exports.guess = function guess() {};\nmodule.exports = require('./missing');\n")],
        vec![],
    );
    assert_eq!(find(&ctx, "fwd.js", &default_want()), None);
}

#[test]
fn zut_parity_namespace_member_follows_commonjs_forward() {
    let ctx = project(
        &[("nsfwd.js", "module.exports = require('./real');\n"),
          ("real.js", "function foo() {}\nmodule.exports = { foo };\n")],
        vec![decl(NodeKind::Function, "foo", "real.js", 1, false)],
    );
    let w = ExportWant {
        is_default: false,
        is_namespace: true,
        exported_name: "ns".into(),
        member_name: Some("foo".into()),
    };
    assert_eq!(find(&ctx, "nsfwd.js", &w).as_deref(), Some("foo@real.js"));
}

#[test]
fn require_default_reads_an_es_default_export_when_no_named_default_exists() {
    let ctx = project(
        &[("a.ts", "export default class Foo {}\n")],
        vec![decl(NodeKind::Class, "Foo", "a.ts", 1, true)],
    );
    assert_eq!(
        find(&ctx, "a.ts", &want("default")).as_deref(),
        Some("Foo@a.ts")
    );
}

#[test]
fn a_wildcard_re_export_never_forwards_a_default() {
    let ctx = project(
        &[
            ("barrel.ts", "export * from './a';\n"),
            ("a.ts", "export default class Foo {}\n"),
        ],
        vec![decl(NodeKind::Class, "Foo", "a.ts", 1, true)],
    );
    assert_eq!(find(&ctx, "barrel.ts", &want("default")), None);
}

#[test]
fn a_namespace_member_continues_through_export_star_as() {
    let ctx = project(
        &[
            ("index.ts", "export * as core from './core';\n"),
            ("core.ts", "export function fn() {}\n"),
        ],
        vec![decl(NodeKind::Function, "fn", "core.ts", 1, true)],
    );
    let w = ExportWant {
        is_default: false,
        is_namespace: true,
        exported_name: "core".into(),
        member_name: Some("core.fn".into()),
    };
    assert_eq!(find(&ctx, "index.ts", &w).as_deref(), Some("fn@core.ts"));
}

#[test]
fn a_namespace_member_is_an_export_of_the_module() {
    let ctx = project(
        &[("util.ts", "export function helper() {}\n")],
        vec![decl(NodeKind::Function, "helper", "util.ts", 1, true)],
    );
    let w = ExportWant {
        is_default: false,
        is_namespace: true,
        exported_name: "util".into(),
        member_name: Some("helper".into()),
    };
    assert_eq!(find(&ctx, "util.ts", &w).as_deref(), Some("helper@util.ts"));
}

#[test]
fn a_chain_is_followed_up_to_the_depth_limit_and_no_further() {
    let reach = |hops: usize| {
        let mut files: Vec<(String, String)> = (0..hops)
            .map(|i| {
                (
                    format!("m{i}.ts"),
                    format!("export * from './m{}';\n", i + 1),
                )
            })
            .collect();
        files.push((format!("m{hops}.ts"), "export function deep() {}\n".into()));
        let refs: Vec<(&str, &str)> = files
            .iter()
            .map(|(p, c)| (p.as_str(), c.as_str()))
            .collect();
        let ctx = project(
            &refs,
            vec![decl(
                NodeKind::Function,
                "deep",
                &format!("m{hops}.ts"),
                1,
                true,
            )],
        );
        find(&ctx, "m0.ts", &want("deep"))
    };
    assert!(reach(REEXPORT_MAX_DEPTH).is_some());
    assert!(reach(REEXPORT_MAX_DEPTH + 1).is_none());
}

#[test]
fn a_cycle_does_not_hide_a_declaration_reachable_on_another_branch() {
    let ctx = project(
        &[
            ("a.ts", "export * from './b';\nexport * from './c';\n"),
            ("b.ts", "export * from './a';\n"),
            ("c.ts", "export function deep() {}\n"),
        ],
        vec![decl(NodeKind::Function, "deep", "c.ts", 1, true)],
    );
    assert_eq!(
        find(&ctx, "a.ts", &want("deep")).as_deref(),
        Some("deep@c.ts")
    );
}
