//! Shared fixtures for the VB.NET unit tests: a VB.NET node, a `references` reference, a two-file project with a type
//! `Win32` read from a class `Caller`, a value `Theme` named like its type, and a type `Box` with a `Shared` member
//! named like an instance one.

use ::resolve_context_memory::MemoryContext;
use ::resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::{EdgeKind, Language, Node, NodeKind};

/// A VB.NET node spanning `start..=end`.
pub(crate) fn vb(id: &str, kind: NodeKind, name: &str, qn: &str, file: &str, start: u32, end: u32) -> Node {
    let mut n = node(id, kind, name, qn, file, Language::Vbnet, start);
    n.end_line = end;
    n
}

/// A VB.NET `references` reference from `from` (column 10).
pub(crate) fn reference(from: &str, name: &str, file: &str, line: u32) -> UnresolvedRef {
    uref(from, name, EdgeKind::References.into(), file, Language::Vbnet, line)
}

/// `Win32.vb`: class `Win32` with a `Shared` constant `SWP_NOSIZE` (line 2), a `Shared Sub Reload` (3-4) and a function
/// `Flags` (5-7) reading `Win32.SWP_NOSIZE` at line 6. `Caller.vb`: class `Caller` with `Move` (2-4) reading it at
/// line 3 and `Shadow(Win32 As Object)` (5-7) at line 6.
pub(crate) fn fixture() -> MemoryContext {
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
    ] {
        ctx.add_node(n);
    }
    ctx
}

/// `T.vb`: class `Theme` (1-4) with a `Shared` field `Dark` and a field `Name`; class `Form` (5-10) with a field `Theme
/// As Theme` (line 6, VB.NET's "Color Color") and `Run` (7-9) reading `Theme.Dark` at line 8, column 12.
pub(crate) fn theme() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("T.vb", "Public Class Theme\n    Public Shared Dark As Integer\n    Public Name As String\nEnd Class\nPublic Class Form\n    Public Theme As Theme\n    Sub Run()\n        x = Theme.Dark\n    End Sub\nEnd Class\n");
    let mut dark = vb("dark", NodeKind::Field, "Dark", "Theme::Dark", "T.vb", 2, 2);
    dark.is_static = Some(true);
    for n in [
        vb("theme", NodeKind::Class, "Theme", "Theme", "T.vb", 1, 4),
        dark,
        vb("name", NodeKind::Field, "Name", "Theme::Name", "T.vb", 3, 3),
        vb("form", NodeKind::Class, "Form", "Form", "T.vb", 5, 10),
        vb("theme_field", NodeKind::Field, "Theme", "Form::Theme", "T.vb", 6, 6),
        vb("run", NodeKind::Method, "Run", "Form::Run", "T.vb", 7, 9),
    ] {
        ctx.add_node(n);
    }
    ctx
}

/// `fixture()` with `Box.vb`: class `Box` (1-5) with an instance property `Size` (line 2), a `Shared` property `Size`
/// of the same qualified name (line 3) and a property declared `[Default]` (line 4).
pub(crate) fn box_fixture() -> MemoryContext {
    let mut ctx = fixture();
    ctx.add_file("Box.vb", "Public Class Box\n    Public Property Size As Integer\n    Public Shared Property Size As Integer\n    Public Property [Default] As Integer\nEnd Class\n");
    let mut shared = vb("size_shared", NodeKind::Property, "Size", "Box::Size", "Box.vb", 3, 3);
    shared.is_static = Some(true);
    for n in [
        vb("box", NodeKind::Class, "Box", "Box", "Box.vb", 1, 5),
        vb("size", NodeKind::Property, "Size", "Box::Size", "Box.vb", 2, 2),
        shared,
        vb("default", NodeKind::Property, "[Default]", "Box::[Default]", "Box.vb", 4, 4),
    ] {
        ctx.add_node(n);
    }
    ctx
}
