// codechi:test rit
use super::match_vb_member_read;
use super::vb_test_support::{box_fixture, fixture, reference, theme, vb};
use ::resolve_base::context::MemoryContext;
use ::resolve_base::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared::{EdgeKind, NodeKind};

type Summary = (String, f64, ResolvedBy, Option<EdgeKind>, Vec<String>);

fn summary(read: Option<ResolvedRef>) -> Option<Summary> {
    read.map(|r| {
        let also = r.also_targets.into_iter().map(|a| a.target_node_id).collect();
        (r.target_node_id, r.confidence, r.resolved_by, r.edge_kind, also)
    })
}

fn row(target: &str, confidence: f64, by: ResolvedBy, edge: Option<EdgeKind>, also: &[&str]) -> Option<Summary> {
    Some((target.into(), confidence, by, edge, also.iter().map(|a| a.to_string()).collect()))
}

/// The `Win32` fixture with an enum `Win32.ShowWindowCommands` and a namespace `Acme.Billing` declaring `Invoice`.
fn win32() -> MemoryContext {
    let mut ctx = fixture();
    ctx.add_file("A.vb", "Namespace Acme.Billing\n    Public Class Invoice\n    End Class\nEnd Namespace\n");
    for n in [
        vb("enum", NodeKind::Enum, "ShowWindowCommands", "Win32::ShowWindowCommands", "Win32.vb", 2, 2),
        vb("billing", NodeKind::Namespace, "Billing", "Acme.Billing", "A.vb", 1, 4),
        vb("invoice", NodeKind::Class, "Invoice", "Acme.Billing::Invoice", "A.vb", 2, 3),
    ] {
        ctx.add_node(n);
    }
    ctx
}

/// `win32()` with a Module `Globals` declaring `Public Win32 As Object` at line `at`, its head `at` lines down.
fn with_module(at: usize) -> MemoryContext {
    let mut ctx = win32();
    let attributes = "<A>\n".repeat(at - 1);
    ctx.add_file("G.vb", &format!("{attributes}Public Module Globals\n    Public Win32 As Object\nEnd Module\n"));
    let line = at as u32;
    ctx.add_node(vb("globals", NodeKind::Class, "Globals", "Globals", "G.vb", 1, line + 2));
    ctx.add_node(vb("global", NodeKind::Field, "Win32", "Globals::Win32", "G.vb", line + 1, line + 1));
    ctx
}

// Fork vbnet-receivers.ts:1706-1804, line by line: through a type's name (read_through, a method run, a nested type),
// through a value (`{T}`, "Color Color" for an instance member), through a namespace, a `Shared` member before an
// instance one of the same name, a member declared `[name]`; nothing for a bound or shadowed head, an unknown link, or
// the read's own member run through `Me`.
#[test]
fn zut_match_vb_member_read() {
    let ctx = win32();
    let mut caller_field = win32();
    caller_field.add_node(vb("caller_field", NodeKind::Field, "Win32", "Caller::Win32", "Caller.vb", 1, 1));
    let theme = theme();
    let boxed = box_fixture();
    let qualified = ResolvedBy::QualifiedName;
    let instance = ResolvedBy::InstanceMethod;
    let from_move = |name: &str| reference("move", name, "Caller.vb", 3);
    let in_theme = |name: &str| UnresolvedRef { column: 12, ..reference("run", name, "T.vb", 8) };
    let rows: Vec<(&str, &MemoryContext, UnresolvedRef, Option<Summary>)> = vec![
        ("type member", &ctx, from_move("Win32.SWP_NOSIZE"), row("field", 0.9, qualified, None, &["win32"])),
        ("inside the type", &ctx, reference("flags", "Win32.SWP_NOSIZE", "Win32.vb", 6), row("field", 0.9, qualified, None, &[])),
        ("type case", &ctx, from_move("win32.SWP_NOSIZE"), row("field", 0.9, qualified, None, &["win32"])),
        ("member case", &ctx, from_move("Win32.swp_nosize"), row("field", 0.9, qualified, None, &["win32"])),
        ("nested type", &ctx, from_move("Win32.ShowWindowCommands"), row("enum", 0.9, qualified, None, &["win32"])),
        ("method runs", &ctx, from_move("Win32.Reload"), row("reload", 0.85, qualified, Some(EdgeKind::Calls), &[])),
        ("cast value", &ctx, from_move("{Win32}.SWP_NOSIZE"), row("field", 0.9, instance, None, &[])),
        ("namespace", &ctx, from_move("Acme.Billing.Invoice"), row("invoice", 0.9, qualified, None, &[])),
        ("shadowed", &ctx, reference("shadow", "Win32.SWP_NOSIZE", "Caller.vb", 6), None),
        ("Me lacks it", &ctx, from_move("Me.SWP_NOSIZE"), None),
        ("own member through Me", &ctx, from_move("Me.Move"), None),
        ("unknown link", &ctx, from_move("Win32.Inner.X"), None),
        ("field of the type around", &caller_field, from_move("Win32.SWP_NOSIZE"), None),
        ("Color Color shared", &theme, in_theme("Theme.Dark"), row("dark", 0.9, qualified, None, &["theme"])),
        ("Color Color instance", &theme, in_theme("Theme.Name"), row("name", 0.9, instance, None, &["theme_field"])),
        ("Shared before instance", &boxed, from_move("Box.Size"), row("size_shared", 0.9, qualified, None, &["box"])),
        ("bracketed name", &boxed, from_move("Box.Default"), row("default", 0.9, qualified, None, &["box"])),
    ];
    for (case, ctx, r, expected) in rows {
        assert_eq!(summary(match_vb_member_read(&r, ctx)), expected, "{case}");
    }
}

// Fork vbnet-receivers.ts:496-508, :1026-1041: a Module's variable named like the type binds the name as an `Object`
// value; fork bug, kept: a Module head past its three-line window is not seen, so the read goes through the type.
#[test]
fn zut_match_vb_member_read_module_window() {
    let r = reference("move", "Win32.SWP_NOSIZE", "Caller.vb", 3);
    assert_eq!(summary(match_vb_member_read(&r, &with_module(1))), None);
    assert_eq!(summary(match_vb_member_read(&r, &with_module(4))), row("field", 0.9, ResolvedBy::QualifiedName, None, &["win32"]));
}
