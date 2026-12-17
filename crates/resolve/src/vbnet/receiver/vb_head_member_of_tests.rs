// codechi:test rit
use super::vb_head_member_of;
use crate::vbnet::vb_test_support::{reference, theme, vb};
use ::resolve_base::context::MemoryContext;
use ::shared::NodeKind;

// Fork vbnet-receivers.ts:1648-1681: the value member a bare name before the dot reads, when the line names it at the
// reference's column; never `Me` or `{T}`, a local, a method, or a name not written there.
#[test]
fn zut_vb_head_member_of() {
    let mut ctx: MemoryContext = theme();
    ctx.add_file("U.vb", "Public Class Form2\n    Private noty As NotifyIcon\n    Sub Run(p As Form2)\n        [noty] .Visible = p.Run\n        Run.X = 1\n    End Sub\nEnd Class\n");
    for n in [
        vb("form2", NodeKind::Class, "Form2", "Form2", "U.vb", 1, 7),
        vb("noty", NodeKind::Field, "noty", "Form2::noty", "U.vb", 2, 2),
        vb("run2", NodeKind::Method, "Run", "Form2::Run", "U.vb", 3, 6),
    ] {
        ctx.add_node(n);
    }
    for (head, from, file, line, column, expected) in [
        ("Theme", "run", "T.vb", 8, 12, Some("theme_field")),
        ("Theme", "run", "T.vb", 8, 10, None),
        ("Me", "run", "T.vb", 8, 12, None),
        ("{Theme}", "run", "T.vb", 8, 12, None),
        ("[noty]", "run2", "U.vb", 4, 8, Some("noty")),
        ("p", "run2", "U.vb", 4, 26, None),
        ("Run", "run2", "U.vb", 5, 8, None),
    ] {
        let mut r = reference(from, "x.y", file, line);
        r.column = column;
        let got = vb_head_member_of(head, &r, &ctx);
        assert_eq!(got.as_ref().map(|n| n.id.as_str()), expected, "{head} at {file}:{line}:{column}");
    }
}
