// codechi:test rit
//! Array and object creation pinned by fork-extract on Arrays.vb.
use ::shared::NodeKind;
use super::vbnet_support::{extract, node};

// Fork tree-sitter.ts VB.NET instantiation branch; Arrays.vb fork output.
#[test]
fn zit_vbnet_object_construction_but_not_array_construction() {
    let r = extract("Class Demo\n    Sub Run()\n        Dim obj = New Foo(1)\n        Dim bytes = New Byte(1023)\n        Dim objects = New Foo() {New Foo(2)}\n    End Sub\nEnd Class\n");
    let run = node(&r, NodeKind::Method, "Run");
    let instantiations: Vec<_> = r.unresolved_references.iter().filter(|x| x.from_node_id == run.id && x.reference_kind.as_str() == "instantiates").map(|x| (x.reference_name.as_str(), x.line, x.column)).collect();
    assert_eq!(instantiations, [("Foo", 3, 18), ("Foo", 5, 33)]);
}
