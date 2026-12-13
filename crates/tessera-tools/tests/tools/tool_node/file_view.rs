use super::*;

pub(super) fn rit_a_file_alone_is_read_with_its_blast_radius() {
    // The query of golden node/commands-mod-lines.txt (`node -f <file> --offset 20 --limit 40`), in small.
    let repo = repo();
    let text = repo.text(
        "node",
        json!({"file": "commands/mod.rs", "offset": 2, "limit": 2}),
    );
    let dependents = repo
        .project()
        .graph()
        .dependent_file_paths("src/commands/mod.rs");
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(
        lines[0],
        format!(
            "**src/commands/mod.rs** — 11 lines, 3 symbols · {}",
            dependents_summary(&dependents)
        )
    );
    assert_eq!(
        lines[1..4],
        [
            "",
            "2\tpub fn dispatch(command: u8) -> u8 {",
            "3\t    start(command)"
        ]
    );
    assert_eq!(
        lines[5],
        "(lines 2–3 of 11 — pass `offset`/`limit` for another range, or `node <symbol>` for one symbol in full)"
    );
}

pub(super) fn rit_symbols_only_is_the_files_symbol_map() {
    // The query of golden node/commands-mod-symbols.txt (`node -f <file> --symbols-only`).
    let repo = repo();
    let text = repo.text(
        "node",
        json!({"file": "src/commands/mod.rs", "symbolsOnly": true}),
    );
    assert!(text.starts_with("**src/commands/mod.rs** — "), "{text}");
    assert!(text.contains("\n\n**Symbols**\n"), "{text}");
    assert!(text.contains("- `dispatch` (function) "), "{text}");
    assert!(text.contains("- `run_all` (function) "), "{text}");
    assert!(text.ends_with(
        "\n\n> Drop `symbolsOnly` (or pass `offset`/`limit`) to read the source, like Read.\n\nIndex: no revision write 1"
    ), "{text}");
}

pub(super) fn rit_a_changed_file_shows_no_source_and_is_listed_stale() {
    // The staleness rule of the fork's renderNodeSection (#1474) under SPEC-codegraph-server rule 55, over golden
    // node/codex-memory-store's query shape: no line read from disk, and the file listed stale before the Index line.
    let repo = IndexedRepo::new("node-stale", FILES);
    std::fs::write(
        repo.root().join("src/commands/run.rs"),
        "// moved down\n\npub fn go(c: u8) -> u8 { c }\n",
    )
    .unwrap();
    let text = repo.text(
        "node",
        json!({"symbol": "go", "includeCode": true}),
    );
    assert!(
        text.contains("**Location:** src/commands/run.rs:1 — ⚠ as of the last index sync;"),
        "{text}"
    );
    assert!(!text.contains("moved down"), "{text}");
    assert!(!text.contains("```"), "{text}");
    assert!(
        text.contains("> ⚠ `src/commands/run.rs` changed on disk since this index, so its source is left out"),
        "{text}"
    );
    assert!(
        text.ends_with("\n\nStale: src/commands/run.rs\nIndex: no revision write 1"),
        "{text}"
    );
}
