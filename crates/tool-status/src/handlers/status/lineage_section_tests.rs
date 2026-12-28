use crate::handlers::status::{StatusLineage, StatusLineageGraph, StatusLineageStep};

use super::lineage_section::lineage_section;

#[test]
fn zut_lineage_section_lines_per_shape() {
    let graph = |id, commit: &str, state: &str| StatusLineageGraph {
        id,
        commit: commit.into(),
        state: state.into(),
    };
    let pin = |id, commit: &str| graph(id, commit, "retiring");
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
                step("main", Some(graph(42, a, "published")), None, Some(pin(41, b))),
                step("feature", Some(graph(12, b, "published")), None, Some(pin(11, a))),
            ]),
            "Graph main: newest 42 at a1b2c3d published; pinned 41 at b1c2d3e\nGraph feature: newest 12 at b1c2d3e published; pinned 11 at a1b2c3d",
        ),
        (
            "preparing newest",
            StatusLineage::Read(vec![step(
                "main", Some(graph(43, a, "preparing")), None, Some(pin(41, b)),
            )]),
            "Graph main: newest 43 at a1b2c3d preparing; pinned 41 at b1c2d3e",
        ),
        (
            "retiring newest with short commit",
            StatusLineage::Read(vec![step(
                "main", Some(graph(40, "abc", "retiring")), None, Some(pin(41, b)),
            )]),
            "Graph main: newest 40 at abc retiring; pinned 41 at b1c2d3e",
        ),
        (
            "null newest",
            StatusLineage::Read(vec![step("main", None, None, Some(pin(41, b)))]),
            "Graph main: newest none; pinned 41 at b1c2d3e",
        ),
        (
            "in progress present",
            StatusLineage::Read(vec![step(
                "main",
                Some(graph(42, a, "published")),
                Some(graph(43, b, "preparing")),
                Some(pin(41, b)),
            )]),
            "Graph main: newest 42 at a1b2c3d published; in progress 43 at b1c2d3e preparing; pinned 41 at b1c2d3e",
        ),
        (
            "in progress null",
            StatusLineage::Read(vec![step(
                "main", Some(graph(42, a, "published")), None, Some(pin(41, b)),
            )]),
            "Graph main: newest 42 at a1b2c3d published; pinned 41 at b1c2d3e",
        ),
        (
            "null pinned",
            StatusLineage::Read(vec![step(
                "main", Some(graph(42, a, "published")), None, None,
            )]),
            "Graph main: newest 42 at a1b2c3d published; pinned none",
        ),
        (
            "not read",
            StatusLineage::NotRead,
            "**Lineage:** not read (no registry, another format, or busy)",
        ),
        ("read with no steps", StatusLineage::Read(vec![]), ""),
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
