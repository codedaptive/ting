// codechi:test rit
use super::super::vb_test_support::vb;
use super::vb_supertypes_of;
use crate::vbnet::types::VbType;
use ::resolve_base::context::MemoryContext;
use ::shared::NodeKind;

/// A supertype as `Name(Args)!@file:line`, `!` marking an `Implements` one.
fn show(t: &VbType) -> String {
    let args: Vec<&str> = t.args.iter().flatten().map(|a| a.name.as_str()).collect();
    let mark = if t.implemented { "!" } else { "" };
    format!("{}({}){mark}@{}:{}", t.name, args.join(","), t.file.as_deref().unwrap_or(""), t.line.unwrap_or(0))
}

// Fork vbnet-receivers.ts:519-552: every part's opening Inherits / Implements statements, `:=` not splitting one.
#[test]
fn zut_vb_supertypes_of_reads_every_part() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "C.vb",
        "<Serializable>\nPublic Class Child : Inherits Base(Of Widget)\n    Implements IDisposable, IThing\n#If DEBUG Then\n    Private x As Integer\n    Inherits Late\nEnd Class\n",
    );
    ctx.add_file("P.vb", "Partial Public Class Child\n    Inherits Extra\nEnd Class\n");
    ctx.add_file("K.vb", "Public Class K\n    <Obsolete(Message:=1)>\n    Inherits Base\nEnd Class\n");
    ctx.add_node(vb("child", NodeKind::Class, "Child", "Child", "C.vb", 2, 7));
    ctx.add_node(vb("child_p", NodeKind::Class, "Child", "Child", "P.vb", 1, 3));
    let rows: [(_, &[&str]); 2] = [
        (
            vb("child", NodeKind::Class, "Child", "Child", "C.vb", 2, 7),
            &["Base(Widget)@C.vb:2", "IDisposable()!@C.vb:2", "IThing()!@C.vb:2", "Extra()@P.vb:1"],
        ),
        // Not in the index: its own declaration is read.
        (vb("k", NodeKind::Class, "K", "K", "K.vb", 1, 4), &["Base()@K.vb:1"]),
    ];
    for (t, want) in rows {
        let got: Vec<String> = vb_supertypes_of(&t, &ctx).iter().map(show).collect();
        assert_eq!(got, want, "{}", t.id);
    }
}
