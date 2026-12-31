// codechi:test rit
use std::path::PathBuf;

use ::repo_state::WorktreeIndexMismatch;
use ::shared::PROGRAM_NAME;
use crate::handlers::status::{StatusLineage, StatusLineageGraph, StatusLineageStep};

use super::change_counts::ChangeCounts;
use super::render_status::render_status;
use super::status_facts::StatusFacts;

fn facts() -> StatusFacts {
    StatusFacts {
        files: 3,
        nodes: 12,
        edges: 20,
        db_bytes: 131_072,
        last_indexed_ms: Some(1_761_912_896_789),
        changes: None,
        search_sidecar: true,
        pending_references: 0,
        nodes_by_kind: vec![("file".into(), 3), ("function".into(), 9)],
        files_by_language: vec![("python".into(), 1), ("rust".into(), 2)],
        running_version: "0.1.0".into(),
        running_extraction_version: 28,
        built_with_version: Some("1.6.2".into()),
        built_with_extraction_version: Some(28),
        reindex_recommended: false,
        parsed_by_language: vec![("python".into(), 1), ("rust".into(), 1)],
        lineage: StatusLineage::NotRead,
    }
}

fn expected_status_without_lineage() -> &'static str {
    "**Ting Status**\n\
        \n\
        **Files indexed:** 3\n\
        **Total nodes:** 12\n\
        **Total edges:** 20\n\
        **Database size:** 0.13 MB\n\
        **Latest file indexed:** 2025-10-31T12:14:56.789Z\n\
        **Changes since index:** unknown (measurement timed out or failed; do not assume the index is current)\n\
        **Backend:** PersistenceKit (SQLite) — full WAL + search sidecar\n\
        **Index built with:** Ting v1.6.2 (extraction 28)\n\
        **Running Ting:** v0.1.0 (extraction 28)\n\
        **Re-index recommended:** no\n\
        **Journal mode:** wal (concurrent reads safe)\n\
        \n\
        **Nodes by Kind:**\n\
        - file: 3\n\
        - function: 9\n\
        \n\
        **Languages:**\n\
        - python: 1\n\
        - rust: 2 (1 with symbols)"
}

fn expected_status() -> String {
    format!("{}\n\n**Lineage:** not read (no registry, another format, or busy)", expected_status_without_lineage())
}

#[test]
fn zut_prints_the_forks_lines_in_its_order() {
    assert_eq!(render_status(&facts(), None), expected_status());
}

const G41: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
const G42: &str = "2c26b46b68ffc68ff99b453c1d30413413422d706483bfa0f98a5e886266e7ae";

#[test]
fn zut_lineage_section_ends_the_status_text() {
    let cases = [
        (
            "not read",
            StatusLineage::NotRead,
            expected_status(),
        ),
        (
            "one step",
            StatusLineage::Read(vec![StatusLineageStep {
                branch: "main".into(),
                parent: Some("root".into()),
                scope_digest: "scope-digest".into(),
                newest: Some(StatusLineageGraph {
                    id: G42.into(),
                    commit: "a1b2c3d4e5f60718293a4b5c6d7e8f9012345678".into(),
                    state: "published".into(),
                }),
                in_progress: None,
                pinned: Some(StatusLineageGraph {
                    id: G41.into(),
                    commit: "b1c2d3e4f5061728394a5b6c7d8e9f0123456789".into(),
                    state: "retiring".into(),
                }),
            }]),
            format!(
                "{}\n\nGraph main: newest {G42} at a1b2c3d published; pinned {G41} at b1c2d3e",
                expected_status_without_lineage()
            ),
        ),
        (
            "no steps",
            StatusLineage::Read(vec![]),
            expected_status_without_lineage().to_string(),
        ),
    ];
    let mut failures = Vec::new();
    for (name, lineage, expected) in cases {
        let facts = StatusFacts {
            lineage,
            ..facts()
        };
        let actual = render_status(&facts, None);
        if actual != expected {
            failures.push(format!("{name}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn zut_prints_the_forks_lines_in_reindex_recommended_wording() {
    let facts = StatusFacts {
        reindex_recommended: true,
        ..facts()
    };
    let text = render_status(&facts, None);
    assert!(
        text.contains(&format!(
            "\n**Re-index recommended:** yes — the user can run `{PROGRAM_NAME} index`\n"
        )),
        "{text}"
    );
}

#[test]
fn zut_prints_the_forks_lines_in_unindexed_status_even_with_stamps() {
    let facts = StatusFacts {
        last_indexed_ms: None,
        ..facts()
    };
    let text = render_status(&facts, None);
    assert!(
        text.contains("\n**Index built with:** not indexed yet\n"),
        "{text}"
    );
}

#[test]
fn zut_prints_the_forks_lines_in_indexed_status_without_stamps() {
    let facts = StatusFacts {
        built_with_version: None,
        built_with_extraction_version: None,
        ..facts()
    };
    let text = render_status(&facts, None);
    assert!(
        text.contains(
            "\n**Index built with:** an earlier Ting version (extraction unknown)\n"
        ),
        "{text}"
    );
}

#[test]
fn zut_counts_changes_pending_references_and_no_sidecar_have_their_lines() {
    let facts = StatusFacts {
        last_indexed_ms: None,
        changes: Some(ChangeCounts {
            added: 1,
            modified: 2,
            removed: 0,
        }),
        search_sidecar: false,
        pending_references: 7,
        nodes_by_kind: vec![("file".into(), 0)],
        ..facts()
    };
    let text = render_status(&facts, None);
    assert!(text.contains("\n**Latest file indexed:** never\n"));
    assert!(text.contains("\n**Changes since index:** 1 added, 2 modified, 0 removed\n"));
    assert!(text.contains(
        "\n**Backend:** PersistenceKit (SQLite) — full WAL, no search sidecar (LIKE and fuzzy search only)\n"
    ));
    assert!(text.contains(&format!(
        "\n**Pending resolution:** ⚠ 7 references from an interrupted index run — some caller/impact edges are \
         missing until the next sync (any file change triggers it, or run `{PROGRAM_NAME} sync`)\n\n**Nodes by Kind:**\n\n"
    )));
}

#[test]
fn zut_a_borrowed_index_gets_the_verbose_warning_quoted_under_the_heading() {
    let mismatch = WorktreeIndexMismatch {
        worktree_root: PathBuf::from("/repo/wt"),
        index_root: PathBuf::from("/repo/main"),
    };
    let text = render_status(&facts(), Some(&mismatch));
    let expected_head = format!(
        "**Ting Status**\n\
        \n\
        > ⚠ This Ting index belongs to a different git working tree.\n\
        >   Running in: /repo/wt\n\
        >   Index from: /repo/main\n\
        > Results reflect that tree's code (often a different branch), not this worktree — symbols changed only \
        here are missing. Run \"{PROGRAM_NAME} init -i\" in this worktree for a worktree-local index.\n\
        \n\
        **Files indexed:** 3\n"
    );
    assert!(text.starts_with(&expected_head), "{text}");
}
