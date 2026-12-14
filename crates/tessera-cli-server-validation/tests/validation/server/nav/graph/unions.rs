use super::*;

pub(super) fn validation_the_limit_applies_to_each_definition_and_the_union_independently() {
    let p = &grouping();
    // Callers include the importing file nodes as well as the calling functions.
    for (command, total, per_definition) in [("callers", 6, 4), ("callees", 3, 2)] {
        let out = json(p, command, "work", &["--limit", "1"]);
        assert_eq!((&out["total"], &out["limit"], &out["truncated"]), (&json!(total), &json!(1), &json!(true)), "{command}");
        assert_eq!(array(&out[command]).len(), 1);
        for group in array(&out["definitions"]) {
            assert_eq!((&group["total"], &group["limit"], &group["truncated"]), (&json!(per_definition), &json!(1), &json!(true)));
            assert_eq!(array(&group[command]).len(), 1);
            assert!(!array(&group["edges"]).is_empty());
            let near = if command == "callers" { "source" } else { "target" };
            assert!(array(&group["edges"]).iter().all(|edge| edge[near] == group[command][0]["id"]), "{command}");
        }
        let human = text(p, command, "work", &["--limit", "1"]);
        assert_eq!(human.matches(&format!("Showing 1 of {per_definition}; pass --limit {per_definition} to widen.\n")).count(), 2, "{command}: {human}");
        let complete = json(p, command, "work", &["--limit", "100"]);
        assert_eq!((&complete["total"], &complete["limit"], &complete["truncated"]), (&json!(total), &json!(100), &json!(false)));
        for group in array(&complete["definitions"]) {
            assert_eq!((&group["total"], &group["truncated"]), (&json!(per_definition), &json!(false)));
            assert_eq!(array(&group[command]).len(), per_definition);
        }
    }
}

pub(super) fn validation_impact_depth_applies_within_each_definition_with_its_own_counts() {
    let p = &grouping();
    for depth in [1u64, 2] {
        let out = json(p, "impact", "handle", &["--depth", &depth.to_string()]);
        assert_eq!(out["depth"], depth);
        // Each root also has an importing file node at depth one.
        assert_eq!((&out["nodeCount"], &out["edgeCount"]), (&json!(2 * (depth + 2)), &json!(2 * (depth + 1))), "{depth}");
        for group in array(&out["definitions"]) {
            assert_eq!(group["nodeCount"], depth + 2);
            assert_eq!(array(&group["affected"]).len() as u64, depth + 2);
            assert_eq!(group["edgeCount"], depth + 1);
            assert_eq!(array(&group["edges"]).len() as u64, depth + 1);
        }
    }
}

pub(super) fn validation_definitions_beyond_the_search_cap_are_all_listed_and_each_can_be_narrowed_to() {
    let p = &grouping();
    let out = json(p, "callees", "crowded", &[]);
    assert_eq!(array(&out["definitions"]).len(), 55);
    for group in array(&out["definitions"]) {
        assert_eq!(names(&group["callees"]), vec!["shared"]);
    }
    let narrowed = json(p, "callees", "crowded", &["--file", "crowd/def-54.js"]);
    assert_eq!(array(&narrowed["definitions"]).len(), 1);
    assert_eq!(narrowed["definitions"][0]["definition"]["filePath"], "crowd/def-54.js");
}

pub(super) fn validation_callers_text_reports_unlinked_references() {
    let p = &unlinked_callers();
    let qualified_expected = "\nCallers of \"LiteralStrategy::is_match\" (0):\n\n\
         method LiteralStrategy::is_match (rust) — src/lib.rs:11\nℹ No callers found in the index for \"LiteralStrategy::is_match\"\n\
         \n> 3 references named \"is_match\" were not linked to any definition; callers may be among them:\n\
         > - src/lib.rs:24\n> - src/lib.rs:25\n> - src/lib.rs:26\n";
    let cases = [
        (None, "callers", "is_match", "\nCallers of \"is_match\" — 3 distinct definitions (narrow with --file):\n\
         \nmethod LiteralStrategy::is_match (rust) — src/lib.rs:11 (0):\n\n  (no callers found in the index)\n\
         \nmethod PrefixStrategy::is_match (rust) — src/lib.rs:15 (0):\n\n  (no callers found in the index)\n\
         \nmethod SuffixStrategy::is_match (rust) — src/lib.rs:19 (0):\n\n  (no callers found in the index)\n\
         \n> 3 references named \"is_match\" were not linked to any definition; callers may be among them:\n\
         > - src/lib.rs:24\n> - src/lib.rs:25\n> - src/lib.rs:26\n"),
        (None, "callers", "LiteralStrategy::is_match", qualified_expected),
        (Some("UPDATE unresolved_refs SET reference_name='is_match', name_tail='' WHERE status='failed' AND line=24"), "callers", "LiteralStrategy::is_match", qualified_expected),
        (None, "callers", "lonely", "\nCallers of \"lonely\" (0):\n\nfunction lonely (rust) — src/lib.rs:30\nℹ No callers found in the index for \"lonely\"\n"),
        (None, "callees", "is_match", "\nCallees of \"is_match\" — 3 distinct definitions (narrow with --file):\n\
         \nmethod LiteralStrategy::is_match (rust) — src/lib.rs:11 (0):\n\n  (no callees found in the index)\n\
         \nmethod PrefixStrategy::is_match (rust) — src/lib.rs:15 (0):\n\n  (no callees found in the index)\n\
         \nmethod SuffixStrategy::is_match (rust) — src/lib.rs:19 (0):\n\n  (no callees found in the index)\n"),
    ];
    let mut failures = Vec::new();
    for (update, command, symbol, expected) in cases {
        let isolated = update.map(|sql| {
            let source = std::fs::read_to_string(p.repo().join("src/lib.rs")).unwrap();
            let project = Project::indexed("cli-nav-unlinked-callers-exact-name-only", &[("src/lib.rs", &source)]);
            crate::process::stop(&project.state(), std::time::UNIX_EPOCH);
            let conn = rusqlite::Connection::open(database_path(&project.repo())).unwrap();
            assert_eq!(conn.execute(sql, []).unwrap(), 1, "exact-name-only");
            project
        });
        let label = if update.is_some() { "exact-name-only" } else { "shared" };
        let got = run(isolated.as_ref().unwrap_or(p), command, symbol, &[]);
        if command == "callers" && symbol != "lonely" {
            assert_eq!(
                end_block(command, &got.out).unwrap().1.lines().next().unwrap(),
                "May be missing edges: 3 unresolved references named is_match",
                "{label} {symbol}"
            );
        }
        if got == answered(command, expected, &got) {
            eprintln!("PASS {label} {command} {symbol}");
        } else {
            let want = answered(command, expected, &got).out;
            failures.push(format!("FAIL {label} {command} {symbol}: expected stdout {want:?}; got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

pub(super) fn validation_an_ambiguous_text_answer_with_a_negative_limit_shows_the_forks_counts() {
    let p = &grouping();
    let expected = format!(
        "\nCallers of \"quiet\" — 2 distinct definitions (narrow with --file):\n\
         \nfunction quiet (javascript) — quiet-a.js:1 (0 of 0):\n\n  (no callers found in the index)\nShowing 0 of 0; pass --limit 0 to widen.\n\
         \nfunction quiet (javascript) — quiet-b.js:2 (0 of 1):\n\nShowing 0 of 1; pass --limit 1 to widen.\n"
    );
    assert_text(p, "callers", "quiet", &["-l", "-1"], &expected);
}
