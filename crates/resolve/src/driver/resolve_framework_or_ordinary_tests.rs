// codechi:test rit
use super::ReferenceResolver;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::types::ResolvedBy;

// Fork index.ts:2059-2078: a copybook member no file holds stays unresolved, never name-matched.
#[test]
fn zut_a_cobol_copybook_member_without_a_file_is_not_name_matched() {
    use ::resolve_base::import_resolver::JsImportResolver;
    use ::resolve_base::test_support::{node, uref};
    use ::shared::{EdgeKind, Language, NodeKind};
    let mut ctx = MemoryContext::default();
    ctx.add_file("MAIN.cbl", "       COPY PAUTBPCB.\n       01 PAUTBPCB PIC X.\n");
    for n in [
        node("file", NodeKind::File, "MAIN.cbl", "MAIN.cbl", "MAIN.cbl", Language::Cobol, 1),
        node("var", NodeKind::Variable, "PAUTBPCB", "PAUTBPCB", "MAIN.cbl", Language::Cobol, 2),
    ] {
        ctx.add_node(n);
    }
    let imports = JsImportResolver::new();
    let resolver = ReferenceResolver::new(&ctx).with_imports(&imports);
    let r = uref("file", "PAUTBPCB", EdgeKind::Imports.into(), "MAIN.cbl", Language::Cobol, 1);
    assert_eq!(resolver.resolve_framework_or_ordinary(&r), None);
}

// Fork index.ts:1955-1963: a Razor name resolves through its file's `@using` lines and the `_Imports.razor` files above
// it, at 0.9 by import, before the frameworks; two namespaces naming it, or a C# file, leave it to the later steps.
#[test]
fn zut_a_razor_name_resolves_through_its_usings() {
    use ::resolve_base::test_support::{node, uref};
    use ::shared::{EdgeKind, Language, NodeKind};
    let rows = [
        ("own using", Language::Razor, "Pages/Index.razor", "@using Lib.Models\n<Widget />\n", "", Some("models")),
        ("static using", Language::Razor, "Pages/Index.razor", "  @using static Lib.Models\n<Widget />\n", "", Some("models")),
        ("folder imports", Language::Razor, "Pages/Sub/Index.razor", "<Widget />\n", "@using Lib.Models\n", Some("models")),
        ("two namespaces", Language::Razor, "Pages/Index.razor", "@using Lib.Models\n@using Lib.Other\n<Widget />\n", "", None),
        ("a C# file", Language::Csharp, "Pages/Index.cs", "@using Lib.Models\n<Widget />\n", "", None),
    ];
    for (label, language, path, text, imports, expected) in rows {
        let mut ctx = MemoryContext::default();
        ctx.add_file(path, text);
        ctx.add_file("Pages/_Imports.razor", imports);
        ctx.add_node(node("other", NodeKind::Class, "Widget", "Lib.Other::Widget", "Other/Widget.cs", Language::Csharp, 1));
        ctx.add_node(node("models", NodeKind::Class, "Widget", "Lib.Models::Widget", "Models/Widget.cs", Language::Csharp, 1));
        let r = uref("caller", "Widget", EdgeKind::References.into(), path, language, 2);
        let found = ReferenceResolver::new(&ctx).resolve_framework_or_ordinary(&r);
        let by_import = found.filter(|f| f.resolved_by == ResolvedBy::Import && f.confidence == 0.9);
        assert_eq!(by_import.map(|f| f.target_node_id).as_deref(), expected, "{label}");
    }
}

mod integration {
    use super::ReferenceResolver;
    use ::resolve_base::context::MemoryContext;
    use ::resolve_base::test_support::{node, uref};
    use ::resolve_base::types::UnresolvedRef;
    use ::shared::{EdgeKind, Language, Node, NodeKind};

    fn vb(id: &str, kind: NodeKind, name: &str, qn: &str, file: &str, start: u32, end: u32) -> Node {
        let mut n = node(id, kind, name, qn, file, Language::Vbnet, start);
        n.end_line = end;
        n
    }

    fn fixture() -> MemoryContext {
        let mut ctx = MemoryContext::default();
        ctx.add_file("Win32.vb", "Public Class Win32\n    Public Const SWP_NOSIZE As UInteger = &H1\n    Public Shared Sub Reload()\n    End Sub\n    Public Function Flags() As UInteger\n        Return Win32.SWP_NOSIZE\n    End Function\nEnd Class\n");
        ctx.add_file("Caller.vb", "Public Class Caller\n    Public Sub Move()\n        Dim f = Win32.SWP_NOSIZE\n    End Sub\n    Public Sub Shadow(Win32 As Object)\n        Dim g = Win32.SWP_NOSIZE\n    End Sub\nEnd Class\n");
        let mut field = vb("field", NodeKind::Field, "SWP_NOSIZE", "Win32::SWP_NOSIZE", "Win32.vb", 2, 2);
        field.is_static = Some(true);
        for n in [
            vb("win32", NodeKind::Class, "Win32", "Win32", "Win32.vb", 1, 8),
            field,
            vb("reload", NodeKind::Method, "Reload", "Win32::Reload", "Win32.vb", 3, 4),
            vb("flags", NodeKind::Method, "Flags", "Win32::Flags", "Win32.vb", 5, 7),
            vb("caller", NodeKind::Class, "Caller", "Caller", "Caller.vb", 1, 8),
            vb("move", NodeKind::Method, "Move", "Caller::Move", "Caller.vb", 2, 4),
            vb("shadow", NodeKind::Method, "Shadow", "Caller::Shadow", "Caller.vb", 5, 7),
        ] { ctx.add_node(n); }
        ctx
    }

    fn reference(from: &str, name: &str, file: &str, line: u32) -> UnresolvedRef {
        uref(from, name, EdgeKind::References.into(), file, Language::Vbnet, line)
    }

    fn edges(ctx: &MemoryContext, r: &UnresolvedRef) -> Vec<(String, String, EdgeKind)> {
        let resolver = ReferenceResolver::new(ctx);
        let resolved: Vec<_> = resolver.resolve_one(r).into_iter().collect();
        resolver.create_edges(&resolved).into_iter().map(|e| (e.source, e.target, e.kind)).collect()
    }

    // Fork vbnet-receivers.ts:1563-1588, :1728-1804.
    #[test]
    fn zit_vb_type_member_read_creates_member_and_owner_edges() {
        assert_eq!(edges(&fixture(), &reference("move", "Win32.SWP_NOSIZE", "Caller.vb", 3)), vec![
            ("move".into(), "field".into(), EdgeKind::References),
            ("move".into(), "win32".into(), EdgeKind::References),
        ]);
    }

    // Fork vbnet-receivers.ts:1568-1588 suppresses the owner edge inside the owner.
    #[test]
    fn zit_vb_type_member_read_inside_owner_creates_only_member_edge() {
        assert_eq!(edges(&fixture(), &reference("flags", "Win32.SWP_NOSIZE", "Win32.vb", 6)), vec![
            ("flags".into(), "field".into(), EdgeKind::References),
        ]);
    }

    // Fork vbnet-receivers.ts:406, :1185, :1728-1804 declines a bound receiver.
    #[test]
    fn zit_vb_shadowed_receiver_has_no_owner_edge() {
        assert!(!edges(&fixture(), &reference("shadow", "Win32.SWP_NOSIZE", "Caller.vb", 6)).iter().any(|e| e.1 == "win32"));
    }

    // Fork vbnet-receivers.ts:1791-1799 leaves method references to their own route.
    #[test]
    fn zit_vb_method_read_has_no_owner_edge() {
        assert!(!edges(&fixture(), &reference("move", "Win32.Reload", "Caller.vb", 3)).iter().any(|e| e.1 == "win32"));
    }

    // Fork vbnet-receivers.ts:1445 excludes a braced cast receiver.
    #[test]
    fn zit_vb_cast_receiver_has_no_owner_edge() {
        assert!(!edges(&fixture(), &reference("move", "{Win32}.SWP_NOSIZE", "Caller.vb", 3)).iter().any(|e| e.1 == "win32"));
    }

    // The framework-tie tests fake the crate's FrameworkResolver with `Stub`, so they sit in their own module: the
    // frameworks' `reference` helper would clash with this module's.
    mod framework_tie {
        use super::super::ReferenceResolver;
        use ::resolve_base::context::MemoryContext;
        use ::resolve_base::context::ResolutionContext;
        use ::resolve_base::driver::ImportStrategy;
        use ::resolve_base::types::ResolvedBy;
        use ::resolve_base::types::ResolvedRef;
        use ::resolve_base::types::UnresolvedRef;
        use crate::frameworks::test_support::reference;
        use crate::frameworks::test_support::Stub;
        use crate::frameworks::FrameworkRegistry;
        use std::sync::Arc;

        struct Imported(f64);
        impl ImportStrategy for Imported {
            fn resolve_via_import(
                &self,
                r: &UnresolvedRef,
                _ctx: &dyn ResolutionContext,
            ) -> Option<ResolvedRef> {
                Some(ResolvedRef::new(
                    r,
                    "import-target",
                    self.0,
                    ResolvedBy::Import,
                ))
            }
            fn admits(&self, _r: &UnresolvedRef, _ctx: &dyn ResolutionContext) -> bool {
                true
            }
        }

        #[test]
        fn zit_low_imports_compete_after_frameworks_and_equal_confidence_keeps_the_framework() {
            for (fw, imp, expected) in [
                (0.8, 0.7, "framework-target"),
                (0.7, 0.8, "import-target"),
                (0.8, 0.8, "framework-target"),
                (0.85, 0.9, "import-target"),
            ] {
                let r = reference("claimed");
                let mut registry = FrameworkRegistry::default();
                registry.register(Arc::new(Stub {
                    claims: true,
                    answer: Some(ResolvedRef::new(
                        &r,
                        "framework-target",
                        fw,
                        ResolvedBy::Framework,
                    )),
                    ..Default::default()
                }));
                let ctx = MemoryContext::default();
                let imports = Imported(imp);
                let resolver = ReferenceResolver::new(&ctx)
                    .with_frameworks(registry)
                    .with_imports(&imports);
                assert_eq!(
                    resolver
                        .resolve_framework_or_ordinary(&r)
                        .unwrap()
                        .target_node_id,
                    expected
                );
            }
        }

        // Fork index.ts:2137-2139 (the final reduce) keeps the first of equal confidences; a class method (0.85,
        // name-matcher.ts:25161) ties the framework's 0.85 and loses to it.
        #[test]
        fn zit_a_class_method_at_equal_confidence_keeps_the_framework_answer() {
            use ::resolve_base::test_support::{node, uref};
            use ::shared::{EdgeKind, Language, NodeKind};
            let r = uref("caller", "User.save", EdgeKind::Calls.into(), "main.ts", Language::Typescript, 5);
            let mut registry = FrameworkRegistry::default();
            registry.register(Arc::new(Stub {
                claims: true,
                answer: Some(ResolvedRef::new(&r, "framework-target", 0.85, ResolvedBy::Framework)),
                ..Default::default()
            }));
            let mut ctx = MemoryContext::default();
            for n in [
                node("class", NodeKind::Class, "User", "user.ts::User", "user.ts", Language::Typescript, 5),
                node("save", NodeKind::Method, "save", "user.ts::User::save", "user.ts", Language::Typescript, 15),
            ] {
                ctx.add_node(n);
            }
            let resolver = ReferenceResolver::new(&ctx).with_frameworks(registry);
            assert_eq!(
                resolver.resolve_framework_or_ordinary(&r).unwrap().target_node_id,
                "framework-target"
            );
        }
    }
}
