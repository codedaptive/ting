// codechi:test rit
//! ImportStrategy dispatch for JVM and existing ESM callers.

use super::js_import_resolver::JsImportResolver;
use super::test_fixture::{decl, project};
use crate::driver::ImportStrategy;
use crate::test_support::{context_of, node, uref};
use crate::types::{ResolvedBy, UnresolvedRef};
use ::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

mod integration {
    use super::*;

    fn java_import_fixture(call: &str) -> crate::context::MemoryContext {
        let use_file = "src/main/java/org/lucee/lucli/cli/commands/AiCommand.java";
        let source_file = "src/main/java/org/lucee/lucli/StringOutput.java";
        let decoy_file = "src/main/java/other/Quick.java";
        let mut ctx = context_of(vec![
            node("string-output", NodeKind::Class, "StringOutput", "org.lucee.lucli::StringOutput", source_file, Language::Java, 2),
            node("quick", NodeKind::Class, "Quick", "org.lucee.lucli::StringOutput::Quick", source_file, Language::Java, 3),
            node("success", NodeKind::Method, "success", "org.lucee.lucli::StringOutput::Quick::success", source_file, Language::Java, 4),
            node("decoy-quick", NodeKind::Class, "Quick", "other::Quick", decoy_file, Language::Java, 2),
            node("decoy-success", NodeKind::Method, "success", "other::Quick::success", decoy_file, Language::Java, 3),
            node("caller", NodeKind::Method, "run", "org.lucee.lucli.cli.commands::AiCommand::run", use_file, Language::Java, 4),
        ]);
        ctx.add_file(use_file, &format!("package org.lucee.lucli.cli.commands;\nimport org.lucee.lucli.StringOutput;\nclass AiCommand {{\n  void run() {{ {call}(\"ok\"); }}\n}}\n"));
        ctx.add_file(source_file, "package org.lucee.lucli;\nclass StringOutput {\n  static class Quick {\n    static void success(String s) {}\n  }\n}\n");
        ctx.add_file(decoy_file, "package other;\nclass Quick {\n  static void success(String s) {}\n}\n");
        ctx
    }

    macro_rules! java_import_case {
        ($test:ident, $name:literal, $expected:expr) => {
            #[test]
            fn $test() {
                let ctx = java_import_fixture($name);
                let r = uref("caller", $name, EdgeKind::Calls.into(), "src/main/java/org/lucee/lucli/cli/commands/AiCommand.java", Language::Java, 4);
                let got = ImportStrategy::resolve_via_import(&JsImportResolver::new(), &r, &ctx)
                    .map(|found| (found.target_node_id, found.resolved_by, found.confidence));
                assert_eq!(got, $expected);
            }
        };
    }

    java_import_case!(zit_java_nested_import_success, "StringOutput.Quick.success", Some(("success".into(), ResolvedBy::Import, 0.9)));
    java_import_case!(zit_java_nested_import_missing, "StringOutput.Quick.missing", None);
}

fn reference(name: &str, path: &str, language: Language) -> UnresolvedRef {
    uref("caller", name, ReferenceKind::Edge(EdgeKind::Imports), path, language, 1)
}

#[test]
fn jvm_strategy_dispatch_resolves_java_fqn() {
    // Fork import-resolver.ts:2658-2696.
    let foo = node("foo", NodeKind::Class, "Foo", "com.acme::Foo", "src/Foo.java", Language::Java, 1);
    let ctx = context_of(vec![foo]);
    let r = reference("com.acme.Foo", "src/Use.java", Language::Java);
    let found = ImportStrategy::resolve_via_import(&JsImportResolver::new(), &r, &ctx).unwrap();
    assert_eq!(found.target_node_id, "foo");
    assert_eq!(found.confidence, 0.95);
    assert_eq!(found.resolved_by, ResolvedBy::Import);
}

#[test]
fn jvm_strategy_dispatch_preserves_typescript_imports() {
    // Fork import-resolver.ts:2663; non-JVM references retain the existing ESM strategy.
    let ctx = project(
        &[("a.ts", "export function f() {}\n"), ("use.ts", "import { f } from './a';\n")],
        vec![decl(NodeKind::Function, "f", "a.ts", 1, true)],
    );
    let r = reference("f", "use.ts", Language::Typescript);
    let found = ImportStrategy::resolve_via_import(&JsImportResolver::new(), &r, &ctx).unwrap();
    assert_eq!(found.target_node_id, "f@a.ts:1");
    assert_eq!(found.resolved_by, ResolvedBy::Import);
}
