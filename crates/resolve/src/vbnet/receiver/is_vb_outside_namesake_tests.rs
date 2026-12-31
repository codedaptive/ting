// codechi:test rit
use std::collections::HashMap;

use super::is_vb_outside_namesake;
use crate::vbnet::vb_test_support::vb;
use ::resolve_base::context::MemoryContext;
use ::shared::NodeKind;

// Fork vbnet-receivers.ts:1683-1704: declared as a type of its own name that is no project type.
#[test]
fn zut_is_vb_outside_namesake() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "N.vb",
        "Public Class Form\n    Public Responser As Responser\n    Public Theme As Theme\n    Public Count As Integer\nEnd Class\nPublic Class Theme\nEnd Class\n",
    );
    let nodes = [
        vb("form", NodeKind::Class, "Form", "Form", "N.vb", 1, 5),
        vb("responser", NodeKind::Field, "Responser", "Form::Responser", "N.vb", 2, 2),
        vb("theme_field", NodeKind::Field, "Theme", "Form::Theme", "N.vb", 3, 3),
        vb("count", NodeKind::Field, "Count", "Form::Count", "N.vb", 4, 4),
        vb("theme", NodeKind::Class, "Theme", "Theme", "N.vb", 6, 7),
    ];
    for n in &nodes {
        ctx.add_node(n.clone());
    }
    for (member, expected) in [(&nodes[1], true), (&nodes[2], false), (&nodes[3], false)] {
        assert_eq!(is_vb_outside_namesake(member, &HashMap::new(), &ctx), expected, "{}", member.id);
    }
}
