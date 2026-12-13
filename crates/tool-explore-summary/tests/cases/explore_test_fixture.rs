//! Small call-local fixtures for controller sections and delivery proof.

use tool_explore_gather::ExploreGather;

use shared::{FileRecord, Language, NodeKind};
use source_files::hash_content;

use graph::graph::traversal::Subgraph;
use tool_support_project::test_project::{file_record, node, TestProject};
/// `src/a.ts` on disk. Its record carries this text's size and rule 33 hash, so the file is current, not stale.
pub const SOURCE: &str = "export function alphaFlow() { return 1; }\n";

pub fn project() -> TestProject {
    let p = TestProject::with_rows(
        "explore-controller",
        &[node("alphaFlow", NodeKind::Function, "src/a.ts", Language::Typescript)],
        &[],
        &[FileRecord {
            content_hash: hash_content(SOURCE),
            size: SOURCE.len() as u64,
            ..file_record("src/a.ts", Language::Typescript, 1)
        }],
        true,
    );
    std::fs::create_dir_all(p.root().join("src")).unwrap();
    std::fs::write(p.root().join("src/a.ts"), SOURCE).unwrap();
    p
}
pub fn gather() -> ExploreGather {
    let mut subgraph = Subgraph::default();
    subgraph.insert(node("alphaFlow", NodeKind::Function, "src/a.ts", Language::Typescript));
    subgraph.roots.push("alphaFlow".into());
    ExploreGather {
        query: "alphaFlow".into(),
        match_query: "alphaFlow".into(),
        subgraph,
        pinned: Vec::new(),
        unresolved_paths: Vec::new(),
        outside_paths: Vec::new(),
        anchors: Vec::new(),
        anchor_spans: Default::default(),
        set_aside_note: String::new(),
        exact_ids: Default::default(),
        named_ids: Default::default(),
        tier_ids: Default::default(),
        tier_order: Default::default(),
        named_type_files: Default::default(),
        glue_ids: Default::default(),
        unresolved_names: Vec::new(),
        focus_dropped: false,
        low_confidence: false,
    }
}
