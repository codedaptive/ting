//! Extract/resolve/store integration tests for VB.NET read-through, cases 1–6. Real VB.NET extraction feeds public
//! indexing/resolution and store; no manufactured nodes. Case 4 has two independent outcomes (seven live tests); the
//! corpus count (case 7) belongs to validation, not tested here. No timing or accuracy measurement.

use crate::promoted_rits::fixture as indexed_fixture;

use ::extract_language::extract_language_source;
use ::shared_model::{Edge, EdgeKind, Language, Node};
use indexed_fixture::Indexed;

/// Snapshot the existing real-index fixture; VB.NET uses language extraction, not the kernel-only e2e helper.
struct Graph {
    nodes: Vec<Node>,
    edges: Vec<Edge>,
}

impl Graph {
    fn index(files: &[(&str, &str)]) -> Self {
        let index = Indexed::new("rit-vb-read-through", files);
        let nodes: Vec<Node> = index
            .store
            .all_files()
            .expect("indexed files")
            .iter()
            .flat_map(|file| {
                index
                    .store
                    .nodes_by_file(&file.path)
                    .expect("stored extracted nodes")
            })
            .collect();
        let ids: Vec<_> = nodes.iter().map(|node| node.id.as_str()).collect();
        let edges = index.store.edges_out_of(&ids, &[]).expect("stored edges");
        Self { nodes, edges }
    }

    fn nodes(&self) -> &[Node] {
        &self.nodes
    }
    fn all_edges(&self) -> &[Edge] {
        &self.edges
    }
}

const WIN32: &str = "Public Class Win32\n    Public Const SWP_NOSIZE As UInteger = &H1\n    Public Shared Sub Reload()\n    End Sub\nEnd Class\n";
const ATTRIBUTED_MODULE: &str =
    "<First>\n<Second>\n<Third>\nPublic Module Globals\n    Public Win32 As Object\nEnd Module\n";
const READ: &str = "Public Class Caller\n    Public Sub Move()\n        Dim f = Win32.SWP_NOSIZE\n    End Sub\nEnd Class\n";

fn node<'a>(g: &'a Graph, file: &str, qualified: &str) -> &'a Node {
    let found: Vec<_> = g
        .nodes()
        .iter()
        .filter(|n| n.file_path == file && n.qualified_name == qualified)
        .collect();
    assert_eq!(
        found.len(),
        1,
        "one extracted {file}:{qualified}: {found:?}"
    );
    found[0]
}

/// A negative must have its actual extracted reference; no absence-of-a-call false positive.
fn extracted_read(g: &Graph, file: &str, source: &str, caller: &str, name: &str) {
    let from = node(g, file, caller);
    let extracted =
        extract_language_source(file, source, Language::Vbnet).expect("extract VB read premise");
    assert!(
        extracted
            .unresolved_references
            .iter()
            .any(|r| r.from_node_id == from.id && r.reference_name == name),
        "extractor must record {caller} reading {name}: {:?}",
        extracted.unresolved_references
    );
}

fn references<'a>(g: &'a Graph, file: &str, caller: &str) -> Vec<&'a Edge> {
    let from = node(g, file, caller);
    g.all_edges()
        .iter()
        .filter(|e| e.source == from.id && e.kind == EdgeKind::References)
        .collect()
}

fn targets(g: &Graph, file: &str, caller: &str) -> Vec<String> {
    let mut found: Vec<_> = references(g, file, caller)
        .iter()
        .map(|e| {
            let target = g
                .nodes()
                .iter()
                .find(|n| n.id == e.target)
                .expect("extracted target");
            format!("{}:{}", target.file_path, target.qualified_name)
        })
        .collect();
    found.sort();
    found
}

fn qualified_read(g: &Graph, file: &str, caller: &str) {
    let edges = references(g, file, caller);
    assert!(!edges.is_empty(), "read-through must produce references");
    for edge in edges {
        let metadata = edge.metadata.as_ref().expect("reference metadata");
        assert_eq!(
            metadata.get("confidence").and_then(|v| v.as_f64()),
            Some(0.9)
        );
        assert_eq!(
            metadata.get("resolvedBy").and_then(|v| v.as_str()),
            Some("qualified-name")
        );
    }
}

fn attributed_module_graph() -> Graph {
    let g = Graph::index(&[
        ("Win32.vb", WIN32),
        ("Globals.vb", ATTRIBUTED_MODULE),
        ("Caller.vb", READ),
    ]);
    extracted_read(&g, "Caller.vb", READ, "Caller::Move", "Win32.SWP_NOSIZE");
    assert_eq!(
        node(&g, "Globals.vb", "Globals").start_line,
        1,
        "attributes belong to the extracted module head"
    );
    node(&g, "Globals.vb", "Globals::Win32");
    g
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_extract_and_resolve_vb_member_read_links_constant_and_owner", || {
        let g = Graph::index(&[("Win32.vb", WIN32), ("Caller.vb", READ)]);
        extracted_read(&g, "Caller.vb", READ, "Caller::Move", "Win32.SWP_NOSIZE");
        assert_eq!(
            targets(&g, "Caller.vb", "Caller::Move"),
            ["Win32.vb:Win32", "Win32.vb:Win32::SWP_NOSIZE"]
        );
        qualified_read(&g, "Caller.vb", "Caller::Move");
    }),
    ("rit_extract_and_resolve_vb_read_inside_owner_links_only_constant", || {
        let source = "Public Class Win32\n    Public Const SWP_NOSIZE As UInteger = &H1\n    Public Function Flags() As UInteger\n        Return Win32.SWP_NOSIZE\n    End Function\nEnd Class\n";
        let g = Graph::index(&[("Win32.vb", source)]);
        extracted_read(&g, "Win32.vb", source, "Win32::Flags", "Win32.SWP_NOSIZE");
        assert_eq!(
            targets(&g, "Win32.vb", "Win32::Flags"),
            ["Win32.vb:Win32::SWP_NOSIZE"]
        );
        qualified_read(&g, "Win32.vb", "Win32::Flags");
    }),
    ("rit_extract_and_resolve_vb_parameter_binding_prevents_owner_edge", || {
        let source = "Public Class Caller\n    Public Sub Shadow(Win32 As Object)\n        Dim f = Win32.SWP_NOSIZE\n    End Sub\nEnd Class\n";
        let g = Graph::index(&[("Win32.vb", WIN32), ("Caller.vb", source)]);
        extracted_read(
            &g,
            "Caller.vb",
            source,
            "Caller::Shadow",
            "Win32.SWP_NOSIZE",
        );
        let owner = node(&g, "Win32.vb", "Win32");
        assert!(references(&g, "Caller.vb", "Caller::Shadow")
            .iter()
            .all(|e| e.target != owner.id));
    }),
    ("rit_extract_and_resolve_vb_method_read_does_not_add_owner_edge", || {
        let source = "Public Class Caller\n    Public Sub Move()\n        Dim f = Win32.Reload\n    End Sub\nEnd Class\n";
        let g = Graph::index(&[("Win32.vb", WIN32), ("Caller.vb", source)]);
        extracted_read(&g, "Caller.vb", source, "Caller::Move", "Win32.Reload");
        node(&g, "Win32.vb", "Win32::Reload");
        let owner = node(&g, "Win32.vb", "Win32");
        assert!(references(&g, "Caller.vb", "Caller::Move")
            .iter()
            .all(|e| e.target != owner.id));
    }),
    ("rit_extract_and_resolve_vb_address_of_keeps_single_method_reference", || {
        let session =
            "Public Class AppSession\n    Public Shared Sub OnTick()\n    End Sub\nEnd Class\n";
        let source = "Public Class Caller\n    Public Sub Move()\n        Dim handler As Action = AddressOf AppSession.OnTick\n    End Sub\nEnd Class\n";
        let g = Graph::index(&[("AppSession.vb", session), ("Caller.vb", source)]);
        extracted_read(&g, "Caller.vb", source, "Caller::Move", "AppSession.OnTick");
        assert_eq!(
            targets(&g, "Caller.vb", "Caller::Move"),
            ["AppSession.vb:AppSession::OnTick"]
        );
    }),
    ("rit_extract_and_resolve_vb_shared_property_wins_over_instance_namesake", || {
        let source = "Public Class Box\n    Public Property Size As Integer\n    Public Shared Property Size As Integer\nEnd Class\n";
        let caller = "Public Class Caller\n    Public Sub Move()\n        Dim n = Box.Size\n    End Sub\nEnd Class\n";
        let g = Graph::index(&[("Box.vb", source), ("Caller.vb", caller)]);
        extracted_read(&g, "Caller.vb", caller, "Caller::Move", "Box.Size");
        let sizes: Vec<_> = g
            .nodes()
            .iter()
            .filter(|n| n.file_path == "Box.vb" && n.qualified_name == "Box::Size")
            .collect();
        assert_eq!(
            sizes.len(),
            2,
            "both extracted property declarations: {sizes:?}"
        );
        assert_eq!(
            sizes.iter().filter(|n| n.is_static == Some(true)).count(),
            1
        );
        assert_eq!(
            sizes.iter().filter(|n| n.is_static != Some(true)).count(),
            1
        );
        assert_ne!(sizes[0].id, sizes[1].id, "distinct extracted declarations");
        assert_eq!(
            targets(&g, "Caller.vb", "Caller::Move"),
            ["Box.vb:Box", "Box.vb:Box::Size"]
        );
        let shared = sizes
            .iter()
            .find(|n| n.is_static == Some(true))
            .expect("Shared property");
        assert_eq!(shared.start_line, 3);
        assert!(references(&g, "Caller.vb", "Caller::Move")
            .iter()
            .any(|e| e.target == shared.id));
        qualified_read(&g, "Caller.vb", "Caller::Move");
    }),
    ("rit_extract_and_resolve_vb_three_attributes_pin_fork_module_binding_miss", || {
        // Fork bug, pinned with the fork's answer: vbnet-receivers.ts:496-508 misses Module past its three-line window.
        // Correct answer below.
        let g = attributed_module_graph();
        assert_eq!(
            targets(&g, "Caller.vb", "Caller::Move"),
            ["Win32.vb:Win32", "Win32.vb:Win32::SWP_NOSIZE"]
        );
        qualified_read(&g, "Caller.vb", "Caller::Move");
        // A recognized module really binds Win32: the pin must not pass merely because module binding never works.
        let normal = "Public Module Globals\n    Public Win32 As Object\nEnd Module\n";
        let control = Graph::index(&[
            ("Win32.vb", WIN32),
            ("Globals.vb", normal),
            ("Caller.vb", READ),
        ]);
        extracted_read(
            &control,
            "Caller.vb",
            READ,
            "Caller::Move",
            "Win32.SWP_NOSIZE",
        );
        assert!(!targets(&control, "Caller.vb", "Caller::Move").contains(&"Win32.vb:Win32".into()));
    }),
];

pub(crate) const IGNORED: &[crate::Case] = &[
    // Ignored: "fork wrong: vbnet-receivers.ts:496-508 misses Module under three attributes; correct answer"
    ("rit_extract_and_resolve_vb_attributed_module_should_bind_win32_value", || {
        let g = attributed_module_graph();
        assert!(!targets(&g, "Caller.vb", "Caller::Move").contains(&"Win32.vb:Win32".into()));
    }),
];
