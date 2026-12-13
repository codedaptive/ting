//! Source discovery/extract -> index/resolve -> Store: file-path imports target files, not namesakes.

use crate::promoted_rits::fixture;

use ::shared_model::{EdgeKind, Node, NodeKind, ReferenceKind};
use fixture::Indexed;

fn file_node(index: &Indexed, file: &str) -> Node {
    let nodes = index.store.nodes_by_file(file).unwrap();
    let mut files: Vec<_> = nodes
        .iter()
        .filter(|node| node.kind == NodeKind::File)
        .collect();
    assert_eq!(files.len(), 1, "one extracted file {file}: {nodes:?}");
    files.pop().unwrap().clone()
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_extracted_batch_js_suffix_import_targets_file_not_class", || {
        let file = "DashboardAssets/app.js";
        let index = Indexed::new(
            "file-path-suffix-15408",
            &[
                (file, "import '/OrbitControls.js';\n"),
                (
                    "DashboardAssets/OrbitControls.js",
                    "export class OrbitControls {}\n",
                ),
            ],
        );
        let source = file_node(&index, file);
        let target = file_node(&index, "DashboardAssets/OrbitControls.js");
        let class = index.named("DashboardAssets/OrbitControls.js", "OrbitControls");
        assert_eq!(class.kind, NodeKind::Class);
        let edges = index
            .store
            .edges_out(&source.id, &[EdgeKind::Imports])
            .unwrap();
        assert_eq!(edges.len(), 1, "one persisted import: {edges:?}");
        assert_eq!(edges[0].target, target.id);
        assert_ne!(edges[0].target, class.id);
        let metadata = edges[0].metadata.as_ref().unwrap();
        assert_eq!(metadata["resolvedBy"], "file-path");
        assert_eq!(metadata["confidence"], 0.85);
    }),
    ("rit_extracted_batch_js_non_suffix_decoys_leave_import_unresolved", || {
        let file = "DashboardAssets/app.js";
        let index = Indexed::new(
            "file-path-decline-15408",
            &[
                // Source discovery ignores vendor by default; opt in so the decoy is real.
                (".gitignore", "!vendor/\n"),
                (file, "import '/lib/Orbit.js';\n"),
                ("vendor/Orbit.js", "export {};\n"),
                ("other/Orbit.js", "export {};\n"),
            ],
        );
        let source = file_node(&index, file);
        file_node(&index, "vendor/Orbit.js");
        file_node(&index, "other/Orbit.js");
        let references = index
            .store
            .references_from_nodes(&[&source.id], &[ReferenceKind::Edge(EdgeKind::Imports)])
            .unwrap();
        assert!(
            references
                .iter()
                .any(|reference| reference.reference_name == "/lib/Orbit.js"),
            "the unresolved import must have been extracted: {references:?}"
        );
        let edges = index
            .store
            .edges_out(&source.id, &[EdgeKind::Imports])
            .unwrap();
        assert!(
            edges.is_empty(),
            "non-suffix candidates must not bind: {edges:?}"
        );
    }),
    ("rit_extracted_batch_objc_import_prefers_local_header_over_pods", || {
        let file = "App/Views/ViewController.m";
        let index = Indexed::new(
            "file-path-objc-15408",
            &[
                // Both directories are default-ignored (Vendor matches vendor case-insensitively).
                (".gitignore", "!Pods/\n!vendor/\n"),
                (
                    file,
                    "#import \"X.h\"\n@implementation ViewController\n@end\n",
                ),
                ("Pods/Vendor/X.h", "@interface VendorX\n@end\n"),
                ("App/Views/X.h", "@interface LocalX\n@end\n"),
            ],
        );
        let source = file_node(&index, file);
        let local = file_node(&index, "App/Views/X.h");
        let decoy = file_node(&index, "Pods/Vendor/X.h");
        let edges = index
            .store
            .edges_out(&source.id, &[EdgeKind::Imports])
            .unwrap();
        assert_eq!(edges.len(), 1, "one persisted header import: {edges:?}");
        assert_eq!(edges[0].target, local.id);
        assert_ne!(edges[0].target, decoy.id);
        let metadata = edges[0].metadata.as_ref().unwrap();
        assert_eq!(metadata["resolvedBy"], "file-path");
        assert_eq!(metadata["confidence"], 0.85);
    }),
];
