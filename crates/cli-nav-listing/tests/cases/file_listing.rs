use super::*;

#[test]
fn zit_an_empty_index_says_to_index_first() {
    assert_eq!(run(&[], &[]), (0, format!("{} No files indexed. Run \"{PROGRAM_NAME} index\" first.\n\n{}", G.info, index(&[]))));
    let guidance: Value = serde_json::from_str(&run(&[], &[("--json", "true")]).1).unwrap();
    let keys: Vec<&String> = guidance.as_object().unwrap().keys().collect();
    assert_eq!(keys, ["message", "indexState"]);
    assert_eq!(guidance["message"], format!("{} No files indexed. Run \"{PROGRAM_NAME} index\" first.", G.info));
}

#[test]
fn zit_the_filter_is_a_plain_path_prefix_and_an_empty_one_is_unset() {
    let flat_bare = [("--format", "flat"), ("--no-metadata", "true")];
    assert_eq!(run(&records(), &[flat_bare[0], flat_bare[1], ("--filter", "src")]).1, flat(&["src/a.ts", "src/deep/b.ts"]));
    assert_eq!(run(&records(), &[flat_bare[0], flat_bare[1], ("--filter", "src/de")]).1, flat(&["src/deep/b.ts"]));
    assert_eq!(run(&records(), &[flat_bare[0], flat_bare[1], ("--filter", "")]).1, flat(&["lib/c.py", "src/a.ts", "src/deep/b.ts"]));
}

#[test]
fn zit_the_pattern_is_an_unanchored_glob() {
    let opts = |pattern| [("--format", "flat"), ("--no-metadata", "true"), ("--pattern", pattern)];
    assert_eq!(run(&records(), &opts("*.ts")).1, flat(&["src/a.ts", "src/deep/b.ts"]));
    assert_eq!(run(&records(), &opts("src/*.ts")).1, flat(&["src/a.ts"]));
    assert_eq!(run(&records(), &opts("src/**.ts")).1, flat(&["src/a.ts", "src/deep/b.ts"]));
    assert_eq!(run(&records(), &opts("c.p?")).1, flat(&["lib/c.py"]));
}

#[test]
fn zit_nothing_left_after_the_filters_is_an_info_answer() {
    assert_eq!(
        run(&records(), &[("--filter", "nope")]),
        (0, format!("{} No files found matching the criteria.\n\n{}", G.info, index(&records())))
    );
    let empty: Value = serde_json::from_str(&run(&records(), &[("--filter", "nope"), ("--json", "true")]).1).unwrap();
    assert_eq!(empty["files"], json!([]));
}

#[test]
fn zit_json_is_every_matching_record_in_the_stores_order_whatever_the_format() {
    let (status, out) = run(&records(), &[("--json", "true"), ("--format", "flat"), ("--filter", "src")]);
    assert_eq!(status, 0);
    let answer: Value = serde_json::from_str(&out).unwrap();
    let paths: Vec<&str> = answer["files"].as_array().unwrap().iter().map(|f| f["path"].as_str().unwrap()).collect();
    assert_eq!(paths, ["src/a.ts", "src/deep/b.ts"]);
}

#[test]
fn zit_max_depth_is_parse_int_and_an_empty_or_nan_one_limits_nothing() {
    let (b, l) = (G.tree_branch, G.tree_last);
    let bare = ("--no-metadata", "true");
    let index = index(&records());
    assert_eq!(run(&records(), &[bare, ("--max-depth", "1")]).1, format!("\nProject Structure (3 files):\n\n{b}lib\n{l}src\n\n{index}"));
    assert_eq!(run(&records(), &[bare, ("--max-depth", "1.9")]).1, format!("\nProject Structure (3 files):\n\n{b}lib\n{l}src\n\n{index}"));
    assert_eq!(run(&records(), &[bare, ("--max-depth", "0")]).1, format!("\nProject Structure (3 files):\n\n{index}"));
    let all = run(&records(), &[bare]).1;
    for depth in ["", "abc"] {
        assert_eq!(run(&records(), &[bare, ("--max-depth", depth)]).1, all, "{depth:?}");
    }
}

#[test]
fn zit_grouped_and_flat_end_with_one_blank_line_then_the_index_line() {
    let grouped = run(&records(), &[("--format", "grouped")]).1;
    let index = index(&records());
    assert_eq!(
        grouped,
        format!(
            "\nFiles by Language (3 total):\n\ntypescript (2):\n  src/a.ts (2 symbols)\n  src/deep/b.ts (1 symbols)\n\n\
             python (1):\n  lib/c.py (3 symbols)\n\n{index}"
        )
    );
    assert!(run(&records(), &[("--format", "flat")]).1.ends_with(&format!("(typescript, 1 symbols)\n\n{index}")));
}

#[test]
fn zit_files_ends_with_incomplete_index_alone_from_an_unfinished_index_then_stale_then_index_lines() {
    let missing = "May be missing edges: the index's last build or sync did not finish\n";
    let listing = "\nFiles (3):\n\n  lib/c.py\n  src/a.ts\n  src/deep/b.ts\n\n";
    let rows: [(&str, bool, bool, &str); 4] = [
        ("unfinished: the completeness line", false, false, missing),
        ("finished: no completeness line and never Complete.", true, false, ""),
        ("unfinished and stale: completeness, then the Stale line", false, true, "May be missing edges: the index's last build or sync did not finish\nStale: src/a.ts\n"),
        ("finished and stale: the Stale line alone", true, true, "Stale: src/a.ts\n"),
    ];
    for (name, finished, stale, end) in rows {
        let (text, count) = answer(finished, stale, &[("--format", "flat"), ("--no-metadata", "true")]);
        assert_eq!(text, format!("{listing}{end}Index: no revision write {count}\n"), "{name}");
    }
    let incomplete = json!({"complete": false, "reasons": [{"kind": "incomplete-index", "detail": "the index's last build or sync did not finish"}]});
    let json_rows: [(&str, bool, bool, &[&str]); 4] = [
        ("unfinished", false, false, &["files", "completeness", "indexState"]),
        ("finished", true, false, &["files", "indexState"]),
        ("unfinished and stale", false, true, &["files", "completeness", "indexState", "staleFiles"]),
        ("finished and stale", true, true, &["files", "indexState", "staleFiles"]),
    ];
    for (name, finished, stale, keys) in json_rows {
        let (out, count) = answer(finished, stale, &[("--json", "true")]);
        let value: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(value.as_object().unwrap().keys().collect::<Vec<_>>(), keys, "{name}");
        let paths: Vec<&str> = value["files"].as_array().unwrap().iter().map(|f| f["path"].as_str().unwrap()).collect();
        assert_eq!(paths, ["lib/c.py", "src/a.ts", "src/deep/b.ts"], "{name}");
        if !finished {
            assert_eq!(value["completeness"], incomplete, "{name}");
        }
        assert_eq!((&value["indexState"][0]["revision"], &value["indexState"][0]["writes"]), (&Value::Null, &json!(count)), "{name}");
        if stale {
            assert_eq!(value["staleFiles"], json!(["src/a.ts"]), "{name}");
        }
    }
}
