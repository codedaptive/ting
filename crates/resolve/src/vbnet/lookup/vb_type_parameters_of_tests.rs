// codechi:test rit
use super::super::vb_test_support::vb;
use super::vb_type_parameters_of;
use ::resolve_base::context::MemoryContext;
use ::shared::NodeKind;

// Fork vbnet-receivers.ts:1071-1097: the head's `(Of …)` parameters in order, each with its first type constraint.
#[test]
fn zut_vb_type_parameters_of_reads_the_head() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "G.vb",
        "Public Class Repo(Of T As Entity, In U As {New, Base}, V)\nEnd Class\nPublic Class Pair(Of\n    K,\n    V As Structure)\nEnd Class\nPublic Class Plain\n    Public Sub Run(Of T As IItem)(x As T)\n    End Sub\nEnd Class\n",
    );
    let rows: [(_, &[&str]); 4] = [
        (vb("repo", NodeKind::Class, "Repo", "Repo", "G.vb", 1, 2), &["t=Entity@1", "u=Base@1", "v=-"]),
        (vb("pair", NodeKind::Class, "Pair", "Pair", "G.vb", 3, 6), &["k=-", "v=-"]),
        (vb("plain", NodeKind::Class, "Plain", "Plain", "G.vb", 7, 10), &[]),
        (vb("run", NodeKind::Method, "Run", "Plain::Run", "G.vb", 8, 9), &["t=IItem@8"]),
    ];
    for (n, want) in rows {
        let got: Vec<String> = vb_type_parameters_of(&n, &ctx)
            .iter()
            .map(|(p, c)| match c {
                Some(c) => format!("{p}={}@{}", c.name, c.line.unwrap_or(0)),
                None => format!("{p}=-"),
            })
            .collect();
        assert_eq!(got, want, "{}", n.id);
    }
}
