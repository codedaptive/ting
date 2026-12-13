use super::*;

/// A wider project, for the other paths. In `src/a.rs`: `a signInWithGoogle`, `b signIn` (a method), `c render`, `r
/// reset`; in `lib/b.rs`: `g signInLater`, `e beta`, `m meta`, `z zeta`; every other node a function. By name in
/// byte order: e m c r b g a z. With `sidecar` false, the sidecar file is garbage, so the search has no reader.
fn wide(label: &str, sidecar: bool) -> TestProject {
    let at = |id: &str, kind: NodeKind, name: &str, path: &str| Node {
        name: name.into(),
        qualified_name: name.into(),
        ..node(id, kind, path, Language::Rust)
    };
    let rows = [
        at("a", NodeKind::Function, "signInWithGoogle", "src/a.rs"),
        at("b", NodeKind::Method, "signIn", "src/a.rs"),
        at("c", NodeKind::Function, "render", "src/a.rs"),
        at("r", NodeKind::Function, "reset", "src/a.rs"),
        at("g", NodeKind::Function, "signInLater", "lib/b.rs"),
        at("e", NodeKind::Function, "beta", "lib/b.rs"),
        at("m", NodeKind::Function, "meta", "lib/b.rs"),
        at("z", NodeKind::Function, "zeta", "lib/b.rs"),
    ];
    let files = [file_record("src/a.rs", Language::Rust, 4), file_record("lib/b.rs", Language::Rust, 4)];
    let project = TestProject::with_rows(label, &rows, &[], &files, sidecar);
    if !sidecar {
        let db =
            project.root().join(::store::location::DEFAULT_INDEX_DIR).join(::store::location::DATABASE_FILENAME);
        std::fs::write(search_sidecar_path(&db), b"not sqlite").unwrap();
    }
    project
}

#[test]
fn the_raw_empty_query_is_paged_by_sqlite_and_never_cut() {
    let project = wide("js-limit-empty", true);
    // searchAllByFilters with L * 5 under `LIMIT ?` (queries.ts:1815, :1973); an empty raw query is neither
    // rescored nor cut (:1885).
    check(
        &project,
        "",
        &[],
        &[
            (0.0, ok(&[])),
            // LIMIT -5: every row.
            (-1.0, ok(&["e", "m", "c", "r", "b", "g", "a", "z"])),
            (f64::NAN, mismatch()),
            (f64::INFINITY, mismatch()),
            (f64::NEG_INFINITY, mismatch()),
            (2.5, mismatch()),
            // LIMIT 10: all eight, uncut.
            (2.0, ok(&["e", "m", "c", "r", "b", "g", "a", "z"])),
            // LIMIT 5: the first five by name.
            (1.0, ok(&["e", "m", "c", "r", "b"])),
        ],
    );
}

#[test]
fn a_filter_only_query_with_a_path_filter_reads_a_filtered_page() {
    let project = wide("js-limit-filter-path", true);
    // readFilteredPage with L * 5 (queries.ts:1815, :1934, :1943): 0 none, a positive integer that many, else every
    // row. The functions in `src/` by name, c r a, tie after rescoring; then the cut (:1909).
    check(
        &project,
        "kind:function path:src",
        &[],
        &[
            (0.0, ok(&[])),
            // Every row; slice(0, -1) drops the last.
            (-1.0, ok(&["c", "r"])),
            // Every row; `length > NaN` and `length > Infinity` are false.
            (f64::NAN, ok(&["c", "r", "a"])),
            (f64::INFINITY, ok(&["c", "r", "a"])),
            // Every row; slice(0, -Infinity) is empty.
            (f64::NEG_INFINITY, ok(&[])),
            // 12.5 never equals the page length: every row; slice(0, 2.5) keeps 2.
            (2.5, ok(&["c", "r"])),
            (2.0, ok(&["c", "r"])),
        ],
    );
}

#[path = "indexed_project_search_nodes_js_limit_pages_text.rs"]
mod text;
