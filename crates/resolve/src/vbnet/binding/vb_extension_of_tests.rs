// codechi:test rit
use super::super::vb_test_support::vb;
use super::vb_extension_of;
use crate::vbnet::types::VbType;
use ::resolve_base::context::MemoryContext;
use ::shared::{Language, NodeKind};

fn named(name: &str) -> VbType {
    VbType { name: name.to_string(), ..VbType::default() }
}

// Fork vbnet-receivers.ts:1196-1247.
#[test]
fn zut_vb_extension_of_reads_the_extended_type() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "E.vb",
        "Module Ext\n    <Extension>\n    Public Function Words(s As String) As String()\n    <Extension()> Public Sub Visit(Of T)(items As IEnumerable(Of T), act As Action)\n    <System.Runtime.CompilerServices.ExtensionAttribute> Function First(Of T)(x As T) As T\n    <Extension> Function All(Of T)(x As T()) As Boolean\n    Public Function Plain(s As String) As String\n    <Obsolete> Function Old(s As String) As String\n    <Extension> Function NoArgs() As String\n    <Extension> Shared Function Attr(<Out> ByRef o As Thing) As Boolean\nEnd Module\n",
    );
    // (name, kind, line, Some(param) for an extension)
    let rows = [
        // The attribute on the line above the declaration.
        ("Words", NodeKind::Method, 3, Some(Some(named("String")))),
        ("Visit", NodeKind::Method, 4, Some(Some(VbType { args: Some(vec![named("T")]), ..named("IEnumerable") }))),
        // Its own type parameter: it extends anything.
        ("First", NodeKind::Method, 5, Some(None)),
        ("All", NodeKind::Method, 6, Some(Some(VbType { array: true, ..named("T") }))),
        ("Plain", NodeKind::Method, 7, None),
        ("Old", NodeKind::Method, 8, None),
        ("NoArgs", NodeKind::Method, 9, None),
        ("Attr", NodeKind::Method, 10, Some(Some(named("Thing")))),
        ("Words", NodeKind::Property, 3, None),
    ];
    for (name, kind, line, want) in rows {
        let n = vb(name, kind, name, &format!("Ext::{name}"), "E.vb", line, line);
        let got = vb_extension_of(&n, &ctx);
        assert_eq!(got.as_ref().map(|e| e.node.id.as_str()), want.as_ref().map(|_| name), "{name}");
        assert_eq!(got.map(|e| e.param), want, "{name}");
    }
    let mut csharp = vb("cs", NodeKind::Method, "Words", "Ext::Words", "E.vb", 3, 3);
    csharp.language = Language::Csharp;
    assert_eq!(vb_extension_of(&csharp, &ctx), None);
}
