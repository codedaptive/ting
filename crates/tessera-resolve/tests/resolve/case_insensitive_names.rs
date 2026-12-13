//! Case-insensitive name resolution, with expected edges from fork 4fdda779.

use crate::promoted_rits::fixture as indexed_fixture;

use ::shared_model::EdgeKind;
use indexed_fixture::Indexed;

struct Graph(Indexed);

impl Graph {
    fn index(files: &[(&str, &str)]) -> Self {
        Self(Indexed::new("case-insensitive", files))
    }

    fn edges(&self, file: &str, caller: &str, kind: EdgeKind) -> Vec<String> {
        let mut edges: Vec<_> = self
            .0
            .outgoing(file, caller, kind)
            .into_iter()
            .map(|(edge, target)| {
                let source = self.0.store.node_by_id(&edge.source).unwrap().unwrap();
                let base = target.file_path.rsplit('/').next().unwrap();
                format!(
                    "{} {} -> {} ({}:{})",
                    edge.kind.as_str(), source.qualified_name, target.qualified_name, base, target.start_line
                )
            })
            .collect();
        edges.sort();
        edges
    }
}

pub(crate) const CASES: &[crate::Case] = &[
    ("zit_vbnet", || {
        let owner = "Public Module Win32\n    Public Const SWP_NOSIZE As Integer = 1\nEnd Module\n";
        let cases = [
            ("lowercase", "win32.swp_nosize"),
            ("exact", "Win32.SWP_NOSIZE"),
        ];
        let actual: Vec<_> = cases
            .iter()
            .map(|(label, read)| {
                let caller = format!("Public Class Caller\n    Public Function ReadFlag() As Integer\n        Return {read}\n    End Function\nEnd Class\n");
                let graph = Graph::index(&[("Win32.vb", owner), ("Caller.vb", &caller)]);
                (*label, graph.edges("Caller.vb", "ReadFlag", EdgeKind::References))
            })
            .collect();
        let expected_edges = vec![
            "references Caller::ReadFlag -> Win32 (Win32.vb:1)".to_string(),
            "references Caller::ReadFlag -> Win32::SWP_NOSIZE (Win32.vb:2)".to_string(),
        ];
        assert_eq!(actual, [("lowercase", expected_edges.clone()), ("exact", expected_edges)]);
    }),
    ("zit_cfml", || {
        let graph = Graph::index(&[
            ("base.cfc", "component {\n    function helper() {\n    }\n}\n"),
            ("child.cfc", "component extends=\"BASE\" {\n    function run() {\n        helper();\n    }\n}\n"),
            ("other.cfc", "component {\n    function helper() {\n    }\n}\n"),
        ]);
        assert_eq!(
            graph.edges("child.cfc", "run", EdgeKind::Calls),
            ["calls child::run -> base::helper (base.cfc:2)"]
        );
    }),
];
