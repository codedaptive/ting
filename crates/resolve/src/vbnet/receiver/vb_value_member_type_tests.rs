// codechi:test rit
use std::collections::HashMap;

use super::vb_value_member_type;
use crate::vbnet::types::VbType;
use crate::vbnet::vb_test_support::vb;
use ::resolve_base::context::MemoryContext;
use ::shared::NodeKind;

// Fork vbnet-receivers.ts:1014-1024: a method's return type, else the declared type; a class parameter is what `args`
// gives it, else its constraint (none here).
#[test]
fn zut_vb_value_member_type() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "B.vb",
        "Public Class Box(Of T)\n    Public Item As T\n    Public Size As Integer\n    Function Make() As Widget\n    End Function\n    Sub Run()\n    End Sub\nEnd Class\n",
    );
    let nodes = [
        vb("box", NodeKind::Class, "Box", "Box", "B.vb", 1, 8),
        vb("item", NodeKind::Field, "Item", "Box::Item", "B.vb", 2, 2),
        vb("size", NodeKind::Field, "Size", "Box::Size", "B.vb", 3, 3),
        vb("make", NodeKind::Method, "Make", "Box::Make", "B.vb", 4, 5),
        vb("run", NodeKind::Method, "Run", "Box::Run", "B.vb", 6, 7),
    ];
    for n in &nodes {
        ctx.add_node(n.clone());
    }
    let widget = HashMap::from([("t".to_string(), VbType { name: "Widget".into(), ..VbType::default() })]);
    let none = HashMap::new();
    for (case, member, args, expected) in [
        ("parameter given", &nodes[1], &widget, Some("Widget")),
        ("parameter not given", &nodes[1], &none, None),
        ("field", &nodes[2], &none, Some("Integer")),
        ("function", &nodes[3], &none, Some("Widget")),
        ("sub", &nodes[4], &none, None),
    ] {
        let got = vb_value_member_type(member, &ctx, args);
        assert_eq!(got.as_ref().map(|t| t.name.as_str()), expected, "{case}");
    }
}
