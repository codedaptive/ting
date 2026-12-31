use crate::handlers::status::{StatusLineage, StatusLineageGraph, StatusLineageStep};

use super::lineage_section::lineage_section;

const G11: &str = "60303ae22b998861bce3b28f33eec1be758a213c86c93c076dbe9f558c11c752";
const G12: &str = "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08";
const G40: &str = "baa5a0964d3320fbc0c6a922140453c8513ea24ab8fd0577034804a967248096";
const G41: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
const G42: &str = "2c26b46b68ffc68ff99b453c1d30413413422d706483bfa0f98a5e886266e7ae";
const G43: &str = "fcde2b2edba56bf408601fb721fe9b5c338d10ee429ea04fae5511b68fbf8fb9";

#[test]
fn zut_lineage_section_lines_per_shape() {
    let graph = |id: &str, commit: &str, state: &str| StatusLineageGraph {
        id: id.into(),
        commit: commit.into(),
        state: state.into(),
    };
    let pin = |id: &str, commit: &str| graph(id, commit, "retiring");
    let step = |branch: &str, newest, in_progress, pinned| StatusLineageStep {
        branch: branch.into(),
        parent: (branch == "feature").then(|| "main".into()),
        scope_digest: "scope-digest".into(),
        newest,
        in_progress,
        pinned,
    };
    let a = "a1b2c3d4e5f60718293a4b5c6d7e8f9012345678";
    let b = "b1c2d3e4f5061728394a5b6c7d8e9f0123456789";
    let cases = [
        (
            "published newest and pinned, in order",
            StatusLineage::Read(vec![
                step("main", Some(graph(G42, a, "published")), None, Some(pin(G41, b))),
                step("feature", Some(graph(G12, b, "published")), None, Some(pin(G11, a))),
            ]),
            format!("Graph main: newest {G42} at a1b2c3d published; pinned {G41} at b1c2d3e\nGraph feature: newest {G12} at b1c2d3e published; pinned {G11} at a1b2c3d"),
        ),
        (
            "preparing newest",
            StatusLineage::Read(vec![step(
                "main", Some(graph(G43, a, "preparing")), None, Some(pin(G41, b)),
            )]),
            format!("Graph main: newest {G43} at a1b2c3d preparing; pinned {G41} at b1c2d3e"),
        ),
        (
            "retiring newest with short commit",
            StatusLineage::Read(vec![step(
                "main", Some(graph(G40, "abc", "retiring")), None, Some(pin(G41, b)),
            )]),
            format!("Graph main: newest {G40} at abc retiring; pinned {G41} at b1c2d3e"),
        ),
        (
            "null newest",
            StatusLineage::Read(vec![step("main", None, None, Some(pin(G41, b)))]),
            format!("Graph main: newest none; pinned {G41} at b1c2d3e"),
        ),
        (
            "in progress present",
            StatusLineage::Read(vec![step(
                "main",
                Some(graph(G42, a, "published")),
                Some(graph(G43, b, "preparing")),
                Some(pin(G41, b)),
            )]),
            format!("Graph main: newest {G42} at a1b2c3d published; in progress {G43} at b1c2d3e preparing; pinned {G41} at b1c2d3e"),
        ),
        (
            "in progress null",
            StatusLineage::Read(vec![step(
                "main", Some(graph(G42, a, "published")), None, Some(pin(G41, b)),
            )]),
            format!("Graph main: newest {G42} at a1b2c3d published; pinned {G41} at b1c2d3e"),
        ),
        (
            "null pinned",
            StatusLineage::Read(vec![step(
                "main", Some(graph(G42, a, "published")), None, None,
            )]),
            format!("Graph main: newest {G42} at a1b2c3d published; pinned none"),
        ),
        (
            "not read",
            StatusLineage::NotRead,
            "**Lineage:** not read (no registry, another format, or busy)".to_string(),
        ),
        ("read with no steps", StatusLineage::Read(vec![]), String::new()),
    ];
    let mut failures = Vec::new();
    for (name, lineage, expected) in cases {
        let actual = lineage_section(&lineage);
        if actual != expected {
            failures.push(format!("{name}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
