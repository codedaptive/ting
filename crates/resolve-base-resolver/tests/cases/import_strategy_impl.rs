//! ImportStrategy dispatch for JVM and existing ESM callers.

use resolve_base_resolver::JsImportResolver;

use resolve_base_model::driver::ImportStrategy;
use resolve_context_memory::context_of;
use resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use resolve_base_model::types::ResolvedBy;
use ::shared_model::{EdgeKind, Language, NodeKind};

mod integration {
    use super::*;

    fn java_import_fixture(call: &str) -> resolve_context_memory::MemoryContext {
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

    #[test]
    fn nested_java_members_resolve_only_on_the_imported_type() {
        for (name, expected) in [
            ("StringOutput.Quick.success", Some(("success".into(), ResolvedBy::Import, 0.9))),
            ("StringOutput.Quick.missing", None),
        ] {
            let ctx = java_import_fixture(name);
            let path = "src/main/java/org/lucee/lucli/cli/commands/AiCommand.java";
            let r = uref("caller", name, EdgeKind::Calls.into(), path, Language::Java, 4);
            let got = ImportStrategy::resolve_via_import(&JsImportResolver::new(), &r, &ctx)
                .map(|found| (found.target_node_id, found.resolved_by, found.confidence));
            assert_eq!(got, expected, "{name}");
        }
    }
}

#[test]
fn jvm_strategy_dispatch_resolves_java_fqn() {
    let foo = node("foo", NodeKind::Class, "Foo", "com.acme::Foo", "src/Foo.java", Language::Java, 1);
    let ctx = context_of(vec![foo]);
    let r = uref("caller", "com.acme.Foo", EdgeKind::Imports.into(), "Use.java", Language::Java, 1);
    let found = ImportStrategy::resolve_via_import(&JsImportResolver::new(), &r, &ctx).unwrap();
    assert_eq!(found.target_node_id, "foo");
    assert_eq!(found.confidence, 0.95);
    assert_eq!(found.resolved_by, ResolvedBy::Import);
}

#[test]
fn namespace_import_contract() {
    resolve_base_model::contract::import_strategy(&JsImportResolver::new(), resolve_context_memory::graph);
}
