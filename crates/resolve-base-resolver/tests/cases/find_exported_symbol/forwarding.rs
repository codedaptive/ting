use super::*;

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
fn zut_parity_unresolved_commonjs_forward_falls_back_to_guess() {
    let ctx = project(
        &[("fwd.js", "exports.guess = function guess() {};\nmodule.exports = require('./empty');\n"),
          ("empty.js", "const value = 1;\n")],
        vec![decl(NodeKind::Function, "guess", "fwd.js", 1, true)],
    );
    assert_eq!(find(&ctx, "fwd.js", &default_want()).as_deref(), Some("guess@fwd.js"));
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
