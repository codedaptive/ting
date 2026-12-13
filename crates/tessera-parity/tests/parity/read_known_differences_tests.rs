//! The checked-in known-differences list.
use crate::answer_key::AnswerKey;
use crate::answer_set::AnswerSet;
use crate::compare_answer_sets::compare_answer_sets;
use crate::known_mappings::known_mappings;
use crate::normalise_text::normalise_text;
use crate::read_known_differences::read_known_differences;
use crate::side_substitutions::side_substitutions;

fn zit_the_checked_in_list_has_expected_answers_and_normalisations() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/parity/known-differences.tsv"
    ));
    let rows = read_known_differences(&text.unwrap()).unwrap();
    let ids: Vec<&str> = rows.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "1", "1", "1", "2", "3", "4", "5", "6", "10", "10", "10", "15", "16", "18", "19", "20",
            "21", "22", "25", "26", "27", "28", "29", "30", "31", "32", "33", "34", "35", "36",
            "37", "37", "37", "37", "37", "38", "39"
        ]
    );
    type Handling = (Option<(String, String)>, Vec<String>, Option<String>);
    let of = |id: &str| -> Vec<Handling> {
        rows.iter()
            .filter(|r| r.id == id)
            .map(|r| (r.normalise.clone(), r.answers.clone(), r.json_key.clone()))
            .collect()
    };
    let maps =
        |from: &str, to: &str| -> Handling { (Some((from.into(), to.into())), Vec::new(), None) };
    let names = |patterns: &[&str]| -> Handling {
        (None, patterns.iter().map(|p| p.to_string()).collect(), None)
    };
    let mut wrong = Vec::new();
    for (id, want) in [
        (
            "1",
            vec![
                maps("tessera ", "codegraph "),
                maps("\\<ts ", "codegraph "),
                maps("ccting ", "codegraph "),
            ],
        ),
        ("2", vec![names(&[])]),
        (
            "3",
            vec![names(&[
                "files/queuekit-flat@corpus",
                "files/queuekit-grouped@corpus",
                "files/queuekit-json@corpus",
            ])],
        ),
        ("4", vec![names(&[])]),
        ("5", vec![maps("ccting.db", "codegraph.db")]),
        ("6", vec![names(&[])]),
        (
            "10",
            vec![
                maps(
                    "**Backend:** PersistenceKit (SQLite) — full WAL + search sidecar",
                    "**Backend:** node:sqlite (Node built-in) — full WAL + FTS5",
                ),
                maps(
                    "Backend:   PersistenceKit (SQLite) — full WAL + search sidecar",
                    "Backend:   node:sqlite — built-in (full WAL)",
                ),
                maps(
                    "\"backend\":\"PersistenceKit (SQLite) — full WAL + search sidecar\"",
                    "\"backend\":\"node-sqlite\"",
                ),
            ],
        ),
        ("15", vec![names(&[])]),
        ("16", vec![names(&[])]),
        (
            "18",
            vec![maps("v{version} (extraction ", "v1.6.2 (extraction ")],
        ),
        (
            "21",
            vec![maps("**Total edges:** 1060", "**Total edges:** 951")],
        ),
        (
            "22",
            vec![maps(
                r#"\R\n\n> (?:1 reference named "[^\n]*" was not linked to any definition; it may be a caller:\n> - [^\n]+:[0-9]+|[0-9]+ references named "[^\n]*" were not linked to any definition; callers may be among them:(?:(?:\n> - [^\n]+:[0-9]+){5}\n> - … \+[0-9]+ more|(?:\n> - [^\n]+:[0-9]+){2,5}))"#,
                "",
            )],
        ),
        ("27", vec![names(&["blast/base-json@javascript"])]),
        ("28", vec![names(&["blast/base-json@typescript"])]),
        ("29", vec![names(&["status/text@yaml"])]),
        ("30", vec![names(&["status/text@twig"])]),
        ("31", vec![names(&["files/dir-flat@yaml"])]),
        ("32", vec![names(&["files/dir-tree@yaml"])]),
        ("33", vec![names(&["status/text@razor"])]),
        (
            "35",
            vec![names(&[
                "blast/base@corpus",
                "blast/base-depth1@corpus",
                "blast/base-strict@corpus",
                "blast/base-markdown@corpus",
            ])],
        ),
        ("36", vec![maps(".ccting/", ".codegraph/")]),
        (
            "37",
            vec![
                maps("**Ting Status**", "**CodeGraph Status**"),
                maps("**Running Ting:**", "**Running CodeGraph:**"),
                maps(
                    "**Index built with:** Ting v",
                    "**Index built with:** CodeGraph v",
                ),
                maps("an earlier Ting version", "an earlier CodeGraph version"),
                maps("Ting not initialized", "CodeGraph not initialized"),
            ],
        ),
        ("38", vec![(None, Vec::new(), Some("saved".to_string()))]),
        (
            "39",
            vec![names(&[
                "impact/codex-memory-store@corpus",
                "impact/codex-memory-store-json@corpus",
                "impact/codex-memory-store.fresh@corpus",
                "impact/codex-memory-store.checkpoint@corpus",
            ])],
        ),
    ] {
        let got = of(id);
        if got != want {
            wrong.push(format!("row {id}: got {got:?}, want {want:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    for id in ["25", "26"] {
        assert!(
            of(id).iter().all(|(_, answers, _)| answers.is_empty()),
            "row {id}"
        );
    }
}

fn zit_rust_status_edge_total_normalises_only_on_tesseras_side() {
    let tessera_subs = side_substitutions("", "tessera").unwrap();
    let fork_subs = side_substitutions("", "fork").unwrap();
    for (side, input, expected) in [
        (
            &tessera_subs,
            "**Total nodes:** 278\n**Total edges:** 1060\n",
            "**Total nodes:** 278\n**Total edges:** 951\n",
        ),
        (&tessera_subs, "**Total edges:** 952\n", "**Total edges:** 952\n"),
        (&fork_subs, "**Total edges:** 1060\n", "**Total edges:** 1060\n"),
    ] {
        assert_eq!(normalise_text(input, side), expected, "input: {input}");
    }
    let tessera = normalise_text(
        "**Total nodes:** 278\n**Total edges:** 1060\n",
        &tessera_subs,
    );
    let fork = normalise_text(
        "**Total nodes:** 278\n**Total edges:** 951\n",
        &fork_subs,
    );
    let set = |text: &str| -> AnswerSet {
        [(AnswerKey::new("status", "text"), text.to_string())]
            .into_iter()
            .collect()
    };
    assert_eq!(
        compare_answer_sets(
            &set(&fork),
            &set(&tessera),
        ),
        vec![]
    );
}

fn zit_row_22_unlinked_callers_notes_compare_with_bare_answers() {
    let cases = [
        ("mcp single", "No callers found for \"parse\"\n\n> 1 reference named \"parse\" was not linked to any definition; it may be a caller:\n> - src/a.rs:12\n--- exit 0 ---\n", "No callers found for \"parse\"\n--- exit 0 ---\n", true),
        ("mcp sectioned", concat!("**Callers of run — 2 distinct definitions (narrow with `file`)**\n\n", "### src/a.rs:1\n- (no callers)\n\n### src/b.rs:2\n- (no callers)\n\n", "> 7 references named \"run\" were not linked to any definition; callers may be among them:\n", "> - src/a.rs:12\n> - src/b.rs:23\n> - src/c.rs:34\n> - src/d.rs:45\n> - src/e.rs:56\n> - … +2 more\n--- exit 0 ---\n"), concat!("**Callers of run — 2 distinct definitions (narrow with `file`)**\n\n", "### src/a.rs:1\n- (no callers)\n\n### src/b.rs:2\n- (no callers)\n--- exit 0 ---\n"), true),
        ("mcp single, rule 47 wording and completeness line", "No callers found in the index for \"parse\"\n\n> 1 reference named \"parse\" was not linked to any definition; it may be a caller:\n> - src/a.rs:12\n\nMay be missing edges: 1 unresolved reference named parse\n--- exit 0 ---\n", "No callers found for \"parse\"\n--- exit 0 ---\n", true),
        ("mcp sectioned, rule 47 wording and completeness line", concat!("**Callers of run — 2 distinct definitions (narrow with `file`)**\n\n", "### src/a.rs:1\n- (no callers found in the index)\n\n### src/b.rs:2\n- (no callers found in the index)\n\n", "> 7 references named \"run\" were not linked to any definition; callers may be among them:\n", "> - src/a.rs:12\n> - src/b.rs:23\n> - src/c.rs:34\n> - src/d.rs:45\n> - src/e.rs:56\n> - … +2 more\n\nComplete.\n--- exit 0 ---\n"), concat!("**Callers of run — 2 distinct definitions (narrow with `file`)**\n\n", "### src/a.rs:1\n- (no callers)\n\n### src/b.rs:2\n- (no callers)\n--- exit 0 ---\n"), true),
        ("cli three", "No callers found for \"parse\"\n\n> 3 references named \"parse\" were not linked to any definition; callers may be among them:\n> - src/a.rs:12\n> - src/b.rs:23\n> - src/c.rs:34", "No callers found for \"parse\"", true),
        ("extra line", "No callers found for \"parse\"\n\n> 1 reference named \"parse\" was not linked to any definition; it may be a caller:\n> - src/a.rs:12\nsee also\n--- exit 0 ---\n", "No callers found for \"parse\"\n--- exit 0 ---\n", false),
        ("singular two sites", "No callers found for \"parse\"\n\n> 1 reference named \"parse\" was not linked to any definition; it may be a caller:\n> - src/a.rs:12\n> - src/b.rs:23\n--- exit 0 ---\n", "No callers found for \"parse\"\n--- exit 0 ---\n", false),
        ("plural one site", "No callers found for \"parse\"\n\n> 2 references named \"parse\" were not linked to any definition; callers may be among them:\n> - src/a.rs:12\n--- exit 0 ---\n", "No callers found for \"parse\"\n--- exit 0 ---\n", false),
        ("plural three sites and more", "No callers found for \"parse\"\n\n> 5 references named \"parse\" were not linked to any definition; callers may be among them:\n> - src/a.rs:12\n> - src/b.rs:23\n> - src/c.rs:34\n> - … +2 more\n--- exit 0 ---\n", "No callers found for \"parse\"\n--- exit 0 ---\n", false),
    ];
    let tessera_subs = side_substitutions("", "tessera").unwrap();
    let fork_subs = side_substitutions("", "fork").unwrap();
    let set = |text: String| -> AnswerSet {
        [(AnswerKey::new("callers", "parse"), text)].into_iter().collect()
    };
    let mut failures = Vec::new();
    for (name, tessera, fork, equal) in cases {
        let differences = compare_answer_sets(
            &set(normalise_text(fork, &fork_subs)),
            &set(normalise_text(tessera, &tessera_subs)),
        );
        if differences.is_empty() != equal {
            failures.push((name, differences));
        }
    }
    assert_eq!(failures, vec![]);
}

fn zit_rows_18_25_and_26_track_the_workspace_version() {
    let text = include_str!("known-differences.tsv");
    let rows = read_known_differences(&text).unwrap();
    let ver = env!("CARGO_PKG_VERSION");
    let cases = [
        ("18", format!("v{} (extraction ", ver), "v1.6.2 (extraction "),
        ("25", format!("\"version\":\"{}\"", ver), "\"version\":\"1.6.2\""),
        ("26", format!("\"builtWithVersion\":\"{}\"", ver), "\"builtWithVersion\":\"1.6.2\""),
    ];
    for (id, from, to) in cases {
        let row = rows.iter().find(|row| row.id == id).unwrap();
        assert_eq!(
            known_mappings(std::slice::from_ref(row), ver),
            vec![(from, to.to_string())],
            "row {id}"
        );
    }
}

fn zit_status_json_versions_normalise_and_counts_still_differ() {
    let tessera_subs = side_substitutions("", "tessera").unwrap();
    let fork_subs = side_substitutions("", "fork").unwrap();
    let ver = env!("CARGO_PKG_VERSION");
    let tessera = format!(r#"{{"initialized":true,"version":"{ver}","nodeCount":10,"index":{{"builtWithVersion":"{ver}","builtWithExtractionVersion":28}}}}"#);
    let different_count = format!(r#"{{"initialized":true,"version":"{ver}","nodeCount":11,"index":{{"builtWithVersion":"{ver}","builtWithExtractionVersion":28}}}}"#);
    let fork = r#"{"initialized":true,"version":"1.6.2","nodeCount":10,"index":{"builtWithVersion":"1.6.2","builtWithExtractionVersion":28}}"#;
    let fork_old_version = concat!(r#"{"version":"0.1.0"}"#, "\n");
    assert_eq!(normalise_text(fork_old_version, &fork_subs), fork_old_version);
    let set = |text: String| -> AnswerSet {
        [(AnswerKey::new("status", "json"), text)].into_iter().collect()
    };
    let mut failures = Vec::new();
    for (name, input, equal) in [
        ("versions", &tessera, true),
        ("different count", &different_count, false),
    ] {
        let differences = compare_answer_sets(
            &set(normalise_text(fork, &fork_subs)),
            &set(normalise_text(input, &tessera_subs)),
        );
        if differences.is_empty() != equal {
            failures.push((name, differences));
        }
    }
    assert_eq!(failures, vec![]);
}

case_table! {
    zit_the_checked_in_list_has_expected_answers_and_normalisations,
    zit_rust_status_edge_total_normalises_only_on_tesseras_side,
    zit_row_22_unlinked_callers_notes_compare_with_bare_answers,
    zit_rows_18_25_and_26_track_the_workspace_version,
    zit_status_json_versions_normalise_and_counts_still_differ,
}
