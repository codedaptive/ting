use super::*;

pub(super) fn validation_files_prints_the_tree_by_default_directories_first_in_locale_order() {
    assert_eq!(masked(fixture().run(&["files"])), ok_text(full_tree(&UNICODE_GLYPHS)));
    assert_eq!(masked(fixture().run(&["files", "--format", "bogus"])), ok_text(full_tree(&UNICODE_GLYPHS)));
    let ascii = fixture().run_in(&fixture().repo(), &[("CCTING_ASCII", "1")], &["files"]);
    assert_eq!(masked(ascii), ok_text(full_tree(&ASCII_GLYPHS)));
}

pub(super) fn validation_files_resolves_the_project_from_a_subfolder_or_a_relative_path() {
    let p = fixture();
    let deep = p.repo().join("src/deep");
    let args = ["files", "--format", "flat", "--no-metadata"];
    assert_eq!(masked(p.run_in(&deep, &[], &args)), ok_text(flat_bare(&FLAT_ORDER)));
    assert_eq!(masked(p.run(&["files", "-p", "src", "--format=flat", "--no-metadata"])), ok_text(flat_bare(&FLAT_ORDER)));
}

pub(super) fn validation_files_flat_lists_every_path_in_locale_order_with_metadata() {
    let lines: String = FLAT_ORDER.iter().map(|p| format!("  {p}{}\n", meta(p))).collect();
    assert_eq!(masked(fixture().run(&["files", "--format", "flat"])), ok_text(format!("\nFiles (6):\n\n{lines}\n")));
    assert_eq!(masked(fixture().run(&["files", "--format", "flat", "--no-metadata"])), ok_text(flat_bare(&FLAT_ORDER)));
}

pub(super) fn validation_files_grouped_lists_languages_by_count_then_paths_in_locale_order() {
    let ts = ["a/state.ts", "b/state.ts", "src/deep/inner.ts", "src/util.ts", "Zeta.ts"];
    let ts_lines: String = ts.iter().map(|p| format!("  {p} ({} symbols)\n", count(p))).collect();
    let expected = format!(
        "\nFiles by Language (6 total):\n\ntypescript (5):\n{ts_lines}\npython (1):\n  lib/helper.py ({} symbols)\n\n\n",
        count("lib/helper.py")
    );
    assert_eq!(masked(fixture().run(&["files", "--format", "grouped"])), ok_text(expected));
    let bare: String = ts.iter().map(|p| format!("  {p}\n")).collect();
    let expected = format!("\nFiles by Language (6 total):\n\ntypescript (5):\n{bare}\npython (1):\n  lib/helper.py\n\n\n");
    assert_eq!(masked(fixture().run(&["files", "--format=grouped", "--no-metadata"])), ok_text(expected));
}

pub(super) fn validation_files_filter_is_a_plain_path_prefix() {
    let p = fixture();
    let args = |filter: &'static str| ["files", "--filter", filter, "--format", "flat", "--no-metadata"];
    assert_eq!(masked(p.run(&args("src"))), ok_text(flat_bare(&["src/deep/inner.ts", "src/util.ts"])));
    // The fork's startsWith, not a directory test.
    assert_eq!(masked(p.run(&args("sr"))), ok_text(flat_bare(&["src/deep/inner.ts", "src/util.ts"])));
    assert_eq!(masked(p.run(&args("src/deep"))), ok_text(flat_bare(&["src/deep/inner.ts"])));
}

pub(super) fn validation_files_pattern_is_the_forks_unanchored_glob() {
    let p = fixture();
    let args = |pattern: &'static str| ["files", "--pattern", pattern, "--format", "flat", "--no-metadata"];
    let ts = ["a/state.ts", "b/state.ts", "src/deep/inner.ts", "src/util.ts", "Zeta.ts"];
    assert_eq!(masked(p.run(&args("*.ts"))), ok_text(flat_bare(&ts)));
    assert_eq!(masked(p.run(&args("**/inner*"))), ok_text(flat_bare(&["src/deep/inner.ts"])));
    assert_eq!(masked(p.run(&args("l?b"))), ok_text(flat_bare(&["lib/helper.py"])));
    assert_eq!(masked(p.run(&args("util"))), ok_text(flat_bare(&["src/util.ts"])));
}

pub(super) fn validation_files_with_nothing_left_after_the_filters_says_so_and_succeeds() {
    let info = format!("{} No files found matching the criteria.\n", UNICODE_GLYPHS.info);
    assert_eq!(masked(fixture().run(&["files", "--pattern", "nomatch"])), ok_text(info));
    // Under `--json` nothing matching is the empty answer (SPEC-ting-server rule 53): the empty `files` list, then
    // the index state; the fixture's real index run finished, so no completeness, and nothing listed is stale.
    let empty = fixture().run(&["files", "--filter", "nowhere", "-j"]);
    assert_eq!((empty.code, empty.err.as_str()), (0, ""), "{empty:?}");
    let value: Value = serde_json::from_str(&empty.out).unwrap();
    assert_eq!(value.as_object().unwrap().keys().collect::<Vec<_>>(), ["files", "indexState"], "{value}");
    assert_eq!(value["files"], json!([]));
    assert!(!value["indexState"].as_array().unwrap().is_empty(), "{value}");
}

pub(super) fn validation_files_max_depth_skips_deeper_entries_as_the_fork_compares_numbers() {
    let p = fixture();
    let (b, l) = (UNICODE_GLYPHS.tree_branch, UNICODE_GLYPHS.tree_last);
    let top = format!("\nProject Structure (6 files):\n\n{b}a\n{b}b\n{b}lib\n{b}src\n{l}Zeta.ts{}\n\n", meta("Zeta.ts"));
    assert_eq!(masked(p.run(&["files", "--max-depth", "1"])), ok_text(top.clone()));
    assert_eq!(masked(p.run(&["files", "--max-depth=1x"])), ok_text(top));
    let nothing = ok_text("\nProject Structure (6 files):\n\n\n".to_string());
    assert_eq!(masked(p.run(&["files", "--max-depth", "0"])), nothing);
    assert_eq!(masked(p.run(&["files", "--max-depth", "-1"])), nothing);
    // NaN compares false, so nothing is skipped.
    assert_eq!(masked(p.run(&["files", "--max-depth", "abc"])), ok_text(full_tree(&UNICODE_GLYPHS)));
}

pub(super) fn validation_files_json_is_every_record_pretty_printed_with_its_errors() {
    let p = fixture();
    let records = p.records();
    assert!(records.iter().all(|r| r.errors.as_deref().unwrap_or(&[]).is_empty()));
    let items: Vec<String> = records
        .iter()
        .map(|r| {
            format!(
                "    {{\n      \"path\": {},\n      \"isTest\": false,\n      \"language\": {},\n      \"nodeCount\": {},\n      \"size\": {},\n      \"errors\": []\n    }}",
                json!(r.path), json!(language(r)), r.node_count, r.size
            )
        })
        .collect();
    // One object (SPEC-ting-server rule 53): the `files` list of the records, then the index state of the
    // fixture's finished index, so no completeness, and no stale file.
    let records_text = format!("{{\n  \"files\": [\n{}\n  ],\n  \"indexState\": ", items.join(",\n"));
    for args in [&["files", "-j"][..], &["files", "--json", "--format", "flat"][..]] {
        let r = p.run(args);
        assert_eq!((r.code, r.err.as_str()), (0, ""), "{args:?}: {r:?}");
        assert!(r.out.starts_with(&records_text), "{args:?}: {}", r.out);
        let value: Value = serde_json::from_str(&r.out).unwrap();
        assert_eq!(value.as_object().unwrap().keys().collect::<Vec<_>>(), ["files", "indexState"], "{args:?}");
    }
}

pub(super) fn validation_files_on_an_empty_index_and_a_running_rebuild_say_so() {
    // Its own empty project, so the rebuild lock it writes never touches the shared fixture.
    let p = Project::indexed("cli-nav-empty", &[]);
    let empty = with_state(&format!("{} No files indexed. Run \"{PROGRAM_NAME} index\" first.\n", UNICODE_GLYPHS.info));
    assert_eq!(masked(p.run(&["files"])), ok(empty.clone()));
    let lock = writer_pid_path(&p.repo(), REBUILD_LOCK_FILE);
    std::fs::write(&lock, json!({"pid": std::process::id(), "mode": "rebuild"}).to_string()).unwrap();
    let warning = format!(
        "{} An index rebuild (\"{PROGRAM_NAME} index\") is running in another process — this answer comes from the part of the index it has rebuilt so far.\n",
        UNICODE_GLYPHS.warn
    );
    assert_eq!(masked(p.run(&["files"])), Outcome { code: 0, out: empty, err: warning.clone() });
    let node = p.run(&["node", "nothing"]);
    assert!(node.err.starts_with(&warning), "{node:?}");
    std::fs::remove_file(lock).unwrap();
}
