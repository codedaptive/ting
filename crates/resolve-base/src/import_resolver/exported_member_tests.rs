// codechi:test zit
//! `exported_member`: a member of something a JS-family file exports, by the name a want reads.

use super::export_want::ExportWant;
use super::exported_member::exported_member;
use super::test_fixture::{decl, member, project};
use ::shared::NodeKind;

fn want(
    is_default: bool,
    is_namespace: bool,
    exported_name: &str,
    member_name: Option<&str>,
) -> ExportWant {
    ExportWant {
        is_default,
        is_namespace,
        exported_name: exported_name.into(),
        member_name: member_name.map(Into::into),
    }
}

#[test]
fn zut_exported_member_answers_a_member_by_the_wanted_name() {
    let ctx = project(
        &[
            (
                "m.ts",
                "export const d = { f() {} };\nexport const { f } = d;\nexport function g() {}\n",
            ),
            ("m.py", ""),
        ],
        vec![
            decl(NodeKind::Constant, "d", "m.ts", 1, true),
            member(NodeKind::Function, "d", "f", "m.ts", 1, true),
            decl(NodeKind::Function, "g", "m.ts", 3, true),
            member(NodeKind::Function, "C", "h", "m.py", 1, true),
        ],
    );
    let rows: [(&str, &str, ExportWant, Option<&str>); 5] = [
        (
            "named want",
            "m.ts",
            want(false, false, "f", None),
            Some("d::f@m.ts:1"),
        ),
        (
            "namespace want reads member_name",
            "m.ts",
            want(false, true, "m", Some("f")),
            Some("d::f@m.ts:1"),
        ),
        ("default want", "m.ts", want(true, false, "f", None), None),
        ("python file", "m.py", want(false, false, "h", None), None),
        (
            "own binding is no member",
            "m.ts",
            want(false, false, "g", None),
            None,
        ),
    ];
    for (case, file, w, expected) in rows {
        let actual = exported_member(file, &w, &ctx).map(|n| n.id);
        assert_eq!(actual.as_deref(), expected, "{case}");
    }
}

/// Pins today's flags: the TS extractor gives a class method `is_exported` None
/// (crates/extract-base/src/tree_sitter/symbol_metadata.rs:34, `methods_are_top_level` false), so
/// `import { render } from './m'` does not answer `C::render` (fork :173 at 4fdda779,
/// `__tests__/import-object-member-namesake.test.ts`, "does not answer an import with a class's method").
/// The contrast file `n.ts` flags the same method exported, and the second row asserts that it answers
/// (`exported_member.rs:23`).
#[test]
fn zut_exported_member_skips_a_class_method_the_extractor_leaves_unexported() {
    let class_source = "export class C { render() {} }\n";
    let ctx = project(
        &[("m.ts", class_source), ("n.ts", class_source)],
        vec![
            decl(NodeKind::Class, "C", "m.ts", 1, true),
            // `exported: false` gives `is_exported` None, as the extractor does.
            member(NodeKind::Method, "C", "render", "m.ts", 1, false),
            decl(NodeKind::Class, "C", "n.ts", 1, true),
            member(NodeKind::Method, "C", "render", "n.ts", 1, true),
        ],
    );
    let rows: [(&str, &str, Option<&str>); 2] = [
        ("method as the extractor flags it", "m.ts", None),
        (
            "contrast: same method flagged exported",
            "n.ts",
            Some("C::render@n.ts:1"),
        ),
    ];
    for (case, file, expected) in rows {
        let actual = exported_member(file, &want(false, false, "render", None), &ctx).map(|n| n.id);
        assert_eq!(actual.as_deref(), expected, "{case}");
    }
}
