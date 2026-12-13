use ::shared::NodeKind;
use ::tool_support::handlers::test_graph::source_project;
use ::tool_support::handlers::test_graph::symbol;

use ::tool_node::handlers::node::{handle_node, stale_node_section};
use serde_json::json;
use super::indexed_repo::IndexedRepo;

fn rit_a_changed_file_shows_no_source() {
    let node = symbol("a", NodeKind::Function, "area", "src/lib.rs", 3);
    let project = source_project(
        "stale-section",
        &[("src/lib.rs", "fn area() {}\n")],
        &[node.clone()],
        &[],
    );
    std::fs::write(
        project.root().join("src/lib.rs"),
        "// moved\nfn area() {}\n\n",
    )
    .unwrap();
    let expected = "**area** (function)\n\n**Location:** src/lib.rs:3 — ⚠ as of the last index sync; the file has changed on disk since, so this line may be shifted\n\n\
        > ⚠ `src/lib.rs` changed on disk since this index, so its source is left out and the file is listed as stale at the end. Read the file for its current content; the change is picked up on that project's next index sync.";
    assert_eq!(stale_node_section(&project.open(), &node), expected);
}

fn zit_node_lists_a_gone_file_and_marks_its_section_stale() {
    let repo = IndexedRepo::new("node-gone", &[("src/a.ts", "export function alphaFlow() { return 1; }\n")]);
    std::fs::remove_file(repo.root().join("src/a.ts")).unwrap();
    let args = json!({"symbol": "alphaFlow"}).as_object().unwrap().clone();
    let result = handle_node(&repo.project(), &args, None);
    let text = &result.content[0].text;
    assert!(!result.is_error, "{text}");
    assert!(text.contains("Stale: src/a.ts"), "{text}");
    assert!(text.contains("as of the last index sync"), "{text}");
    assert!(text.contains("source is left out"), "{text}");
    assert!(!text.contains("return 1"), "{text}");
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_a_changed_file_shows_no_source,
        zit_node_lists_a_gone_file_and_marks_its_section_stale,
    );
}
