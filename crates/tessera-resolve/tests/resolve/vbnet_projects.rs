//! VB.NET project-scoped member reads through a real store and project root.

use ::shared_model::{Edge, EdgeKind};
use crate::support::store_index::{store_index, StoreIndex};

fn outgoing<'a>(index: &'a StoreIndex, file: &str, caller: &str, kind: EdgeKind) -> Vec<&'a Edge> {
    let source = index.nodes.iter().find(|n| n.file_path == file && n.qualified_name == caller)
        .expect("extracted caller");
    index.edges.iter().filter(|e| e.source == source.id && e.kind == kind).collect()
}

fn targets(index: &StoreIndex, edges: &[&Edge]) -> Vec<String> {
    let mut found: Vec<_> = edges.iter().map(|edge| {
        let node = index.nodes.iter().find(|n| n.id == edge.target).expect("extracted target");
        format!("{}:{}", node.file_path, node.qualified_name)
    }).collect();
    found.sort();
    found
}

pub(crate) const CASES: &[crate::Case] = &[
    // Fork vbnet-receivers.ts:609-680, 812-855, 1791-1799; index.ts:1905.
    ("zit_vb_address_of_selects_own_projects_module_method", || {
        let easings = "Public Module Easings\n    Public Function Linear(t As Double) As Double\n        Return t\n    End Function\nEnd Module\n";
        let files = [
            ("App/App.vbproj", "<Project />\n"),
            ("Tool/Tool.vbproj", "<Project />\n"),
            ("App/Easings.vb", easings),
            ("Tool/Easings.vb", easings),
            ("App/Center.vb", "Public Class Center\n    Public Sub Animate()\n        Dim f = AddressOf Easings.Linear\n    End Sub\nEnd Class\n"),
        ];
        let index = store_index(&files, false, 10_000);
        let refs = outgoing(&index, "App/Center.vb", "Center::Animate", EdgeKind::References);
        assert_eq!(targets(&index, &refs), ["App/Easings.vb:Easings::Linear"]);
        let metadata = refs[0].metadata.as_ref().expect("resolution metadata");
        assert_eq!(metadata.get("confidence").and_then(|v| v.as_f64()), Some(0.85));
        assert_eq!(metadata.get("resolvedBy").and_then(|v| v.as_str()), Some("qualified-name"));
        assert!(outgoing(&index, "App/Center.vb", "Center::Animate", EdgeKind::Calls).is_empty());
    }),
    // Fork vbnet-receivers.ts:650-680, 888-925, 1754-1766, 1800-1803; vbnet-member-access-scope.test.ts:389-395.
    ("zit_vb_namespace_read_targets_type_and_constant_in_root_namespace", || {
        let files = [
            ("Acme/Acme.vbproj", "<Project><PropertyGroup><RootNamespace>Acme</RootNamespace></PropertyGroup></Project>\n"),
            ("Acme/Billing/Invoice.vb", "Namespace Billing\n    Public Class Invoice\n        Public Const MaxLines As Integer = 5\n    End Class\nEnd Namespace\n"),
            ("Acme/Main.vb", "Public Class Main\n    Public Sub Run()\n        Dim n = Billing.Invoice.MaxLines\n    End Sub\nEnd Class\n"),
        ];
        let index = store_index(&files, false, 10_000);
        let refs = outgoing(&index, "Acme/Main.vb", "Main::Run", EdgeKind::References);
        assert_eq!(targets(&index, &refs), [
            "Acme/Billing/Invoice.vb:Billing::Invoice",
            "Acme/Billing/Invoice.vb:Billing::Invoice::MaxLines",
        ]);
    }),
];
