// codechi:test rit
use super::super::vb_test_support::vb;
use super::vb_declared_return_type;
use crate::vbnet::types::VbType;
use ::resolve_base::context::MemoryContext;
use ::shared::NodeKind;

fn named(name: &str) -> VbType {
    VbType { name: name.to_string(), ..VbType::default() }
}

// Fork vbnet-receivers.ts:1053-1069.
#[test]
fn zut_vb_declared_return_type_reads_the_as_type() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "C.vb",
        "Public Class C\n    Public Function Count() As Integer\n    Public Function Parse(Of T)(text As String) As T\n    Public Sub Run()\n    Public Property Name As String\n    Public Function NoType()\n    Public Function Bad(x As Integer\n    Public Function Wrapped(\n        a As Integer,\n        b As Integer\n    ) As Dictionary(Of String, Foo)\n    Public Function Items As Foo()\nEnd Class\n",
    );
    let rows = [
        ("Count", 2, Some(named("Integer"))),
        ("parse", 3, Some(named("T"))),
        ("Run", 4, None),
        ("Name", 5, Some(named("String"))),
        ("NoType", 6, None),
        ("Bad", 7, None),
        ("Wrapped", 8, Some(VbType { args: Some(vec![named("String"), named("Foo")]), ..named("Dictionary") })),
        ("Items", 12, Some(VbType { array: true, ..named("Foo") })),
        ("Missing", 2, None),
    ];
    for (name, line, want) in rows {
        let n = vb(name, NodeKind::Method, name, &format!("C::{name}"), "C.vb", line, line);
        assert_eq!(vb_declared_return_type(&n, &ctx), want, "{name}");
    }
}
