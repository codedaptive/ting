// codechi:test rit
mod integration {
    use crate::driver::ReferenceResolver;
    use ::resolve_base::context::MemoryContext;
    use ::resolve_base::test_support::{node, uref};
    use ::resolve_base::types::{ResolvedBy, UnresolvedRef};
    use ::shared::{EdgeKind, Language, NodeKind};

    type Spec = (&'static str, NodeKind, &'static str, &'static str, u32, u32, bool);

    fn fixture(source: &str, specs: &[Spec]) -> MemoryContext {
        let mut ctx = MemoryContext::default();
        ctx.add_file("test.vb", source);
        for &(id, kind, name, qualified, start, end, shared) in specs {
            let mut n = node(id, kind, name, qualified, "test.vb", Language::Vbnet, start);
            n.end_line = end;
            if shared { n.is_static = Some(true); }
            ctx.add_node(n);
        }
        ctx
    }

    fn reference(name: &str, kind: EdgeKind, line: u32, column: u32) -> UnresolvedRef {
        let mut r = uref("run", name, kind.into(), "test.vb", Language::Vbnet, line);
        r.column = column;
        r
    }

    fn check(ctx: &MemoryContext, r: &UnresolvedRef, expected: &[(&str, EdgeKind)], by: Option<ResolvedBy>) {
        let resolver = ReferenceResolver::new(ctx);
        let resolved: Vec<_> = resolver.resolve_one(r).into_iter().collect();
        let edges: Vec<_> = resolver.create_edges(&resolved).into_iter()
            .map(|e| (e.source, e.target, e.kind)).collect();
        let wanted: Vec<_> = expected.iter().map(|(target, kind)| ("run".to_string(), target.to_string(), *kind)).collect();
        assert_eq!(edges, wanted);
        if let Some(by) = by {
            assert_eq!(resolved.len(), 1);
            assert_eq!(resolved[0].confidence, 0.9);
            assert_eq!(resolved[0].resolved_by, by);
        }
    }

    // Fork vbnet-receivers.ts:1185-1200, 1728-1774.
    #[test]
    fn zit_vb_local_typed_value_read() {
        let ctx = fixture("Public Class Win32\n  Public Structure RECT\n    Public Left As Integer\n  End Structure\nEnd Class\nPublic Class Caller\n  Sub Run()\n    Dim tt As Win32.RECT\n    tt.Left = 1\n  End Sub\nEnd Class\n", &[
            ("win32", NodeKind::Class, "Win32", "Win32", 1, 5, false),
            ("rect", NodeKind::Struct, "RECT", "Win32::RECT", 2, 4, false),
            ("left", NodeKind::Field, "Left", "Win32::RECT::Left", 3, 3, false),
            ("caller", NodeKind::Class, "Caller", "Caller", 6, 11, false),
            ("run", NodeKind::Method, "Run", "Caller::Run", 7, 10, false),
        ]);
        check(&ctx, &reference("tt.Left", EdgeKind::References, 9, 4), &[("left", EdgeKind::References)], Some(ResolvedBy::InstanceMethod));
    }

    // Fork vbnet-receivers.ts:1660-1681, 1748-1753, 1767-1774.
    #[test]
    fn zit_vb_field_typed_receiver_also_reads_head() {
        let ctx = fixture("Public Class TaskbarCenter\n  Public Shared TaskListPos As RectangleX\n  Public Structure RectangleX\n    Public left As Integer\n  End Structure\n  Sub Run()\n    TaskListPos.left = 1\n  End Sub\nEnd Class\n", &[
            ("taskbar", NodeKind::Class, "TaskbarCenter", "TaskbarCenter", 1, 9, false),
            ("head", NodeKind::Field, "TaskListPos", "TaskbarCenter::TaskListPos", 2, 2, true),
            ("rect", NodeKind::Struct, "RectangleX", "TaskbarCenter::RectangleX", 3, 5, false),
            ("left", NodeKind::Field, "left", "TaskbarCenter::RectangleX::left", 4, 4, false),
            ("run", NodeKind::Method, "Run", "TaskbarCenter::Run", 6, 8, false),
        ]);
        check(&ctx, &reference("TaskListPos.left", EdgeKind::References, 7, 4), &[("left", EdgeKind::References), ("head", EdgeKind::References)], Some(ResolvedBy::InstanceMethod));
    }

    // Fork vbnet-receivers.ts:1660-1681, 1748-1753, 1767.
    #[test]
    fn zit_vb_outside_typed_head_is_read() {
        let ctx = fixture("Public Class Form1\n  Private noty As New NotifyIcon\n  Sub Run()\n    noty.Visible = False\n  End Sub\nEnd Class\n", &[
            ("form", NodeKind::Class, "Form1", "Form1", 1, 6, false),
            ("head", NodeKind::Field, "noty", "Form1::noty", 2, 2, false),
            ("run", NodeKind::Method, "Run", "Form1::Run", 3, 5, false),
        ]);
        check(&ctx, &reference("noty.Visible", EdgeKind::References, 4, 4), &[("head", EdgeKind::References)], Some(ResolvedBy::InstanceMethod));
    }

    // Fork vbnet-receivers.ts:1185-1200, 1354-1382, 1390-1401.
    #[test]
    fn zit_vb_typed_value_call() {
        let ctx = fixture("Public Class LP_Process\n  Sub Allocate(x As Integer)\n  End Sub\nEnd Class\nPublic Class Caller\n  Sub Run()\n    Dim process As New LP_Process(pid)\n    process.Allocate(x)\n  End Sub\nEnd Class\n", &[
            ("process", NodeKind::Class, "LP_Process", "LP_Process", 1, 4, false),
            ("allocate", NodeKind::Method, "Allocate", "LP_Process::Allocate", 2, 3, false),
            ("caller", NodeKind::Class, "Caller", "Caller", 5, 10, false),
            ("run", NodeKind::Method, "Run", "Caller::Run", 6, 9, false),
        ]);
        check(&ctx, &reference("process.Allocate", EdgeKind::Calls, 8, 4), &[("allocate", EdgeKind::Calls)], Some(ResolvedBy::InstanceMethod));
    }

    // Fork vbnet-receivers.ts:1554-1561, 1776-1803.
    #[test]
    fn zit_vb_three_deep_enum_read() {
        let ctx = fixture("Public Class Win32\n  Public Enum ShowWindowCommands\n    Show\n  End Enum\nEnd Class\nPublic Class Caller\n  Sub Run()\n    Dim x = Win32.ShowWindowCommands.Show\n  End Sub\nEnd Class\n", &[
            ("win32", NodeKind::Class, "Win32", "Win32", 1, 5, false),
            ("enum", NodeKind::Enum, "ShowWindowCommands", "Win32::ShowWindowCommands", 2, 4, false),
            ("show", NodeKind::EnumMember, "Show", "Win32::ShowWindowCommands::Show", 3, 3, false),
            ("caller", NodeKind::Class, "Caller", "Caller", 6, 10, false),
            ("run", NodeKind::Method, "Run", "Caller::Run", 7, 9, false),
        ]);
        check(&ctx, &reference("Win32.ShowWindowCommands.Show", EdgeKind::References, 8, 12), &[("show", EdgeKind::References)], Some(ResolvedBy::QualifiedName));
    }

    // Fork index.ts:1905 and vbnet-receivers.ts:1119-1122, 1767.
    #[test]
    fn zit_vb_outside_local_type_does_not_fall_back() {
        let ctx = fixture("Public Class Other\n  Public Length As Integer\nEnd Class\nPublic Class Caller\n  Sub Run()\n    Dim s As String\n    Dim n = s.Length\n  End Sub\nEnd Class\n", &[
            ("other", NodeKind::Class, "Other", "Other", 1, 3, false),
            ("length", NodeKind::Field, "Length", "Other::Length", 2, 2, false),
            ("caller", NodeKind::Class, "Caller", "Caller", 4, 9, false),
            ("run", NodeKind::Method, "Run", "Caller::Run", 5, 8, false),
        ]);
        check(&ctx, &reference("s.Length", EdgeKind::References, 7, 12), &[], None);
    }

    // Fork vbnet-receivers.ts:1130-1151, 1767-1774.
    #[test]
    fn zit_vb_inherited_member_through_value() {
        let ctx = fixture("Public Class Base\n  Public Count As Integer\nEnd Class\nPublic Class Derived\n  Inherits Base\nEnd Class\nPublic Class Caller\n  Sub Run()\n    Dim d As Derived\n    Dim n = d.Count\n  End Sub\nEnd Class\n", &[
            ("base", NodeKind::Class, "Base", "Base", 1, 3, false),
            ("count", NodeKind::Field, "Count", "Base::Count", 2, 2, false),
            ("derived", NodeKind::Class, "Derived", "Derived", 4, 6, false),
            ("caller", NodeKind::Class, "Caller", "Caller", 7, 12, false),
            ("run", NodeKind::Method, "Run", "Caller::Run", 8, 11, false),
        ]);
        ctx.record_supertype("derived", "base");
        check(&ctx, &reference("d.Count", EdgeKind::References, 10, 12), &[("count", EdgeKind::References)], Some(ResolvedBy::InstanceMethod));
    }

    fn holder() -> MemoryContext {
        fixture("Public Class Holder\n  Sub Refresh()\n  End Sub\nEnd Class\nPublic Class Caller\n  Sub Run()\n    Dim h As Holder\n    h.Refresh\n    Dim a = AddressOf h.Refresh\n  End Sub\nEnd Class\n", &[
            ("holder", NodeKind::Class, "Holder", "Holder", 1, 4, false),
            ("refresh", NodeKind::Method, "Refresh", "Holder::Refresh", 2, 3, false),
            ("caller", NodeKind::Class, "Caller", "Caller", 5, 11, false),
            ("run", NodeKind::Method, "Run", "Caller::Run", 6, 10, false),
        ])
    }

    // Fork vbnet-receivers.ts:1734-1744, 1767-1774.
    #[test]
    fn zit_vb_value_method_without_parentheses_runs() {
        check(&holder(), &reference("h.Refresh", EdgeKind::References, 8, 4), &[("refresh", EdgeKind::Calls)], Some(ResolvedBy::InstanceMethod));
    }

    // Fork vbnet-receivers.ts:1734-1744, 1767-1774.
    #[test]
    fn zit_vb_addressof_value_method_only_names_it() {
        check(&holder(), &reference("h.Refresh", EdgeKind::References, 9, 22), &[("refresh", EdgeKind::References)], Some(ResolvedBy::InstanceMethod));
    }
}
