use super::*;

pub(super) fn rit_status_is_the_forks_heading_counts_and_sections() {
    // The query of golden status/text.txt (`status .`).
    let repo = indexed("status");
    let _status = status_calls();
    let text = repo.text("status", json!({}));
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[..2], ["**Ting Status**", ""]);
    assert_eq!(lines[2], format!("**Files indexed:** {}", repo.files.len()));
    assert!(lines[3].starts_with("**Total nodes:** "));
    assert!(lines[4].starts_with("**Total edges:** "));
    assert!(lines[5].starts_with("**Database size:** ") && lines[5].ends_with(" MB"));
    assert_eq!(
        lines[6],
        "**Latest file indexed:** 2025-10-31T12:14:56.789Z"
    );
    assert!(lines[7].starts_with("**Changes since index:** "));
    assert_eq!(
        lines[8],
        "**Backend:** PersistenceKit (SQLite) — full WAL + search sidecar"
    );
    assert_eq!(
        lines[9],
        format!(
            "**Index built with:** Ting v{} (extraction 28)",
            env!("CARGO_PKG_VERSION")
        )
    );
    assert_eq!(
        lines[10],
        format!(
            "**Running Ting:** v{} (extraction 28)",
            env!("CARGO_PKG_VERSION")
        )
    );
    assert_eq!(lines[11], "**Re-index recommended:** no");
    assert_eq!(lines[12], "**Journal mode:** wal (concurrent reads safe)");
    let kinds = lines
        .iter()
        .position(|l| *l == "**Nodes by Kind:**")
        .unwrap();
    let languages = lines.iter().position(|l| *l == "**Languages:**").unwrap();
    assert_eq!(lines[kinds - 1], "");
    let kind_lines = &lines[kinds + 1..languages - 1];
    assert!(kind_lines
        .iter()
        .any(|l| *l == format!("- file: {}", repo.files.len())));
    let names: Vec<&str> = kind_lines
        .iter()
        .map(|l| l[2..].split(':').next().unwrap())
        .collect();
    let mut sorted = names.clone();
    sorted.sort();
    assert_eq!(names, sorted);
    assert_eq!(
        lines[languages + 1..],
        ["- python: 1", "- rust: 3", "", "Index: no revision write 1"]
    );
}

/// No golden holds a stale index; the asserted lines are the fork's MCP `handleStatus` text (`4fdda779`,
/// `src/mcp/tools.ts`:9577-9579) for an index stamped as built by v1.2.3 with extraction 27, with the program name in
/// the re-index hint replaced by `PROGRAM_NAME`. The stored version differs from the running one, so the
/// `Index built with` line can only pass when it is read from the stamp.
pub(super) fn rit_status_is_the_forks_stale_index_build_and_recommendation() {
    let repo = indexed("stale-status");
    let writer = Store::open_writer(&database_path(repo.root())).unwrap();
    writer
        .set_metadata(INDEXED_WITH_EXTRACTION_VERSION_KEY, "27", 1)
        .unwrap();
    writer
        .set_metadata(INDEXED_WITH_VERSION_KEY, "1.2.3", 1)
        .unwrap();
    writer.close().unwrap();
    let _status = status_calls();
    let text = repo.text("status", json!({}));
    assert!(
        text.lines()
            .any(|line| line == "**Index built with:** Ting v1.2.3 (extraction 27)"),
        "{text}"
    );
    assert!(
        text.lines().any(|line| line
            == format!(
                "**Running Ting:** v{} (extraction 28)",
                env!("CARGO_PKG_VERSION")
            )),
        "{text}"
    );
    let reindex_hint =
        format!("**Re-index recommended:** yes — the user can run `{PROGRAM_NAME} index`");
    assert!(text.lines().any(|line| line == reindex_hint), "{text}");
}
