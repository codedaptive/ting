// codechi:test rit
use super::super::vb_test_support::vb;
use super::vb_member_declared_type;
use crate::vbnet::types::VbType;
use ::resolve_base::context::MemoryContext;
use ::shared::NodeKind;

fn named(name: &str) -> VbType {
    VbType { name: name.to_string(), ..VbType::default() }
}

// Fork vbnet-receivers.ts:990-1012.
#[test]
fn zut_vb_member_declared_type_reads_the_declaration() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "C.vb",
        "Public Class C\n    Public Property Name As String\n    Public Property Items() As List(Of Foo)\n    Public Property Made As New Bar()\n    Public Property Grid(i As Integer) As Cell()\n    Private _count As Integer\n    Private _made = New Baz()\n    Private _plain = 3\n    Public ReadOnly Property Open(\n        i As Integer\n    ) As Thing\n    Public Property Unclosed(i As Integer\n    Private x, y As Point\nEnd Class\n",
    );
    let rows = [
        ("Name", NodeKind::Property, 2, Some(named("String"))),
        ("items", NodeKind::Property, 3, Some(VbType { args: Some(vec![named("Foo")]), ..named("List") })),
        // `As New`: the parentheses are the constructor's.
        ("Made", NodeKind::Property, 4, Some(named("Bar"))),
        ("Grid", NodeKind::Property, 5, Some(VbType { array: true, ..named("Cell") })),
        ("_count", NodeKind::Field, 6, Some(named("Integer"))),
        ("_made", NodeKind::Field, 7, Some(named("Baz"))),
        ("_plain", NodeKind::Field, 8, None),
        // A declaration wrapped over its next two lines.
        ("Open", NodeKind::Property, 9, Some(named("Thing"))),
        ("Unclosed", NodeKind::Property, 12, None),
        // fork bug, kept: a field declared in a list without `Dim` (`Private x, y As Point`) reads no type.
        ("x", NodeKind::Field, 13, None),
    ];
    for (name, kind, line, want) in rows {
        let member = vb(name, kind, name, &format!("C::{name}"), "C.vb", line, line);
        assert_eq!(vb_member_declared_type(&member, &ctx), want, "{name}");
    }
}
