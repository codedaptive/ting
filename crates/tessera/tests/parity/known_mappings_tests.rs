// codechi:test rit
//! Rows 1, 5, 10, 18, 21, 22, 25, 26, 36 and 37 normalise Tessera answers to the fork's.
use crate::answer_key::AnswerKey;
use crate::answer_set::AnswerSet;
use crate::compare_answer_sets::compare_answer_sets;
use crate::known_mappings::known_mappings;
use crate::normalise_text::normalise_text;
use crate::read_known_differences::read_known_differences;

fn checked_in_mappings() -> Vec<(String, String)> {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/parity/known-differences.tsv"
    ));
    known_mappings(
        &read_known_differences(&text.unwrap()).unwrap(),
        env!("CARGO_PKG_VERSION"),
    )
}

#[test]
fn known_mappings_fills_the_version_placeholder_at_any_version() {
    let rows = read_known_differences(include_str!("known-differences.tsv")).unwrap();
    for (version, expected, status) in [
        (
            "1.0.0",
            [
                ("v1.0.0 (extraction ", "v1.6.2 (extraction "),
                (r#""version":"1.0.0""#, r#""version":"1.6.2""#),
                (r#""builtWithVersion":"1.0.0""#, r#""builtWithVersion":"1.6.2""#),
            ],
            "**Running Ting:** v1.0.0 (extraction 28)\n",
        ),
        (
            "2.3.4",
            [
                ("v2.3.4 (extraction ", "v1.6.2 (extraction "),
                (r#""version":"2.3.4""#, r#""version":"1.6.2""#),
                (r#""builtWithVersion":"2.3.4""#, r#""builtWithVersion":"1.6.2""#),
            ],
            "**Running Ting:** v2.3.4 (extraction 28)\n",
        ),
    ] {
        let mappings = known_mappings(&rows, version);
        for (from, to) in expected {
            assert!(mappings.contains(&(from.into(), to.into())), "{version}: {from}");
        }
        assert!(
            mappings
                .iter()
                .all(|(from, to)| !from.contains("{version}") && !to.contains("{version}")),
            "{version}"
        );
        if version == "2.3.4" {
            assert!(mappings.iter().all(|(from, _)| !from.contains("1.0.0")));
        }
        assert_eq!(
            normalise_text(status, &mappings),
            "**Running CodeGraph:** v1.6.2 (extraction 28)\n"
        );
    }
}

#[test]
fn zit_checked_in_normalise_rows_give_eighteen_mappings_in_order_row_37() {
    let version = env!("CARGO_PKG_VERSION");
    assert_eq!(
        checked_in_mappings(),
        vec![
            ("tessera ".to_string(), "codegraph ".to_string()),
            ("\\<ts ".to_string(), "codegraph ".to_string()),
            ("ccting ".to_string(), "codegraph ".to_string()),
            ("ccting.db".to_string(), "codegraph.db".to_string()),
            (
                "**Backend:** PersistenceKit (SQLite) — full WAL + search sidecar".to_string(),
                "**Backend:** node:sqlite (Node built-in) — full WAL + FTS5".to_string(),
            ),
            (
                "Backend:   PersistenceKit (SQLite) — full WAL + search sidecar".to_string(),
                "Backend:   node:sqlite — built-in (full WAL)".to_string(),
            ),
            (
                "\"backend\":\"PersistenceKit (SQLite) — full WAL + search sidecar\"".to_string(),
                "\"backend\":\"node-sqlite\"".to_string(),
            ),
            (
                format!("v{version} (extraction "),
                "v1.6.2 (extraction ".to_string(),
            ),
            (
                "**Total edges:** 1060".to_string(),
                "**Total edges:** 951".to_string(),
            ),
            (
                r#"\R\n\n> (?:1 reference named "[^\n]*" was not linked to any definition; it may be a caller:\n> - [^\n]+:[0-9]+|[0-9]+ references named "[^\n]*" were not linked to any definition; callers may be among them:(?:(?:\n> - [^\n]+:[0-9]+){5}\n> - … \+[0-9]+ more|(?:\n> - [^\n]+:[0-9]+){2,5}))"#.to_string(),
                "".to_string(),
            ),
            (
                format!("\"version\":\"{version}\""),
                "\"version\":\"1.6.2\"".to_string(),
            ),
            (
                format!("\"builtWithVersion\":\"{version}\""),
                "\"builtWithVersion\":\"1.6.2\"".to_string(),
            ),
            (".ccting/".to_string(), ".codegraph/".to_string()),
            (
                "**Ting Status**".to_string(),
                "**CodeGraph Status**".to_string(),
            ),
            (
                "**Running Ting:**".to_string(),
                "**Running CodeGraph:**".to_string(),
            ),
            (
                "**Index built with:** Ting v".to_string(),
                "**Index built with:** CodeGraph v".to_string(),
            ),
            (
                "an earlier Ting version".to_string(),
                "an earlier CodeGraph version".to_string(),
            ),
            (
                "Ting not initialized".to_string(),
                "CodeGraph not initialized".to_string(),
            )
        ]
    );
}

#[test]
fn an_answer_differing_only_in_rows_1_5_10_36_and_37_compares_equal_after_normalising() {
    let mut subs = vec![("/w/run".to_string(), "<RUN>".to_string())];
    subs.extend(checked_in_mappings());
    let fork = "**CodeGraph Status**\nIndex: <RUN>/repo/.codegraph/codegraph.db\nRun `codegraph sync` to update.\n**Backend:** node:sqlite (Node built-in) — full WAL + FTS5\n";
    let tessera = normalise_text(
        &format!(
            "**Ting Status**\nIndex: /w/run/repo/.ccting/{}\nRun `tessera sync` to update.\n**Backend:** PersistenceKit (SQLite) — full WAL + search sidecar\n",
            ::store::location::DATABASE_FILENAME
        ),
        &subs,
    );
    let set = |t: &str| -> AnswerSet {
        [(AnswerKey::new("status", "text"), t.to_string())]
            .into_iter()
            .collect()
    };
    assert_eq!(compare_answer_sets(&set(fork), &set(&tessera)), vec![]);
}

#[test]
fn cli_status_text_normalises_sidecar_backend_but_not_no_sidecar() {
    let subs = checked_in_mappings();
    let fork = "  Backend:   node:sqlite — built-in (full WAL)\n";
    assert_ne!(
        normalise_text("  Backend:   PersistenceKit (SQLite) — full WAL, no search sidecar (LIKE and fuzzy search only)", &subs),
        fork
    );
    assert_eq!(
        normalise_text("  Backend:   PersistenceKit (SQLite) — full WAL + search sidecar", &subs),
        fork
    );
}

#[test]
fn cli_status_json_normalises_sidecar_backend_but_not_no_sidecar() {
    let subs = checked_in_mappings();
    let fork = concat!(r#"{"backend":"node-sqlite","journalMode":"wal"}"#, "\n");
    assert_ne!(
        normalise_text(r#"{"backend":"PersistenceKit (SQLite) — full WAL, no search sidecar (LIKE and fuzzy search only)","journalMode":"wal"}"#, &subs),
        fork
    );
    assert_eq!(
        normalise_text(r#"{"backend":"PersistenceKit (SQLite) — full WAL + search sidecar","journalMode":"wal"}"#, &subs),
        fork
    );
}

#[test]
fn status_versions_normalise_without_hiding_extraction_or_bare_versions() {
    let subs = checked_in_mappings();
    let set = |text: &str| -> AnswerSet {
        [(AnswerKey::new("status", "text"), text.to_string())]
            .into_iter()
            .collect()
    };
    assert_eq!(
        normalise_text("serverInfo v0.1.0\n", &subs),
        "serverInfo v0.1.0\n"
    );
    let fork = "**Index built with:** CodeGraph v1.6.2 (extraction 28)\n**Running CodeGraph:** v1.6.2 (extraction 28)\n";
    let version = env!("CARGO_PKG_VERSION");
    let status = |n| {
        format!("**Index built with:** Ting v{version} (extraction {n})\n**Running Ting:** v{version} (extraction {n})\n")
    };
    let tessera = normalise_text(&status(28), &subs);
    assert_eq!(
        tessera,
        "**Index built with:** CodeGraph v1.6.2 (extraction 28)\n**Running CodeGraph:** v1.6.2 (extraction 28)\n"
    );
    assert_eq!(compare_answer_sets(&set(fork), &set(&tessera)), vec![]);

    let older = normalise_text(&status(27), &subs);
    assert_eq!(
        older,
        "**Index built with:** CodeGraph v1.6.2 (extraction 27)\n**Running CodeGraph:** v1.6.2 (extraction 27)\n"
    );
    assert_ne!(compare_answer_sets(&set(fork), &set(&older)), vec![]);
}

#[test]
fn any_other_tessera_spelling_still_differs() {
    let subs = checked_in_mappings();
    let tessera = normalise_text("Run `tessera-sync` now.\n", &subs);
    assert_eq!(tessera, "Run `tessera-sync` now.\n");
}

#[test]
fn zit_row_36_and_37_map_tings_folder_and_wording_and_leave_the_forks_text() {
    let subs = checked_in_mappings();
    let row_5_and_36: Vec<(String, String)> = subs
        .iter()
        .filter(|(from, _)| from == "ccting.db" || from == ".ccting/")
        .cloned()
        .collect();
    let reversed: Vec<(String, String)> = row_5_and_36.iter().rev().cloned().collect();
    let index_path = format!("<RUN>/repo/.ccting/{}", ::store::location::DATABASE_FILENAME);
    let mut failures = Vec::new();
    for (name, input, literals, expected) in [
        ("index path", index_path.as_str(), &subs, "<RUN>/repo/.codegraph/codegraph.db\n"),
        ("rows 5 and 36 alone", "<RUN>/repo/.ccting/ccting.db", &row_5_and_36, "<RUN>/repo/.codegraph/codegraph.db\n"),
        ("rows 36 and 5 alone", "<RUN>/repo/.ccting/ccting.db", &reversed, "<RUN>/repo/.codegraph/codegraph.db\n"),
        ("ccting.json stays", "<RUN>/repo/ccting.json", &subs, "<RUN>/repo/ccting.json\n"),
        ("header", "**Ting Status**", &subs, "**CodeGraph Status**\n"),
        ("no stamp", "**Index built with:** an earlier Ting version (extraction 27)", &subs, "**Index built with:** an earlier CodeGraph version (extraction 27)\n"),
        ("not initialized", "Ting not initialized in <RUN>/repo", &subs, "CodeGraph not initialized in <RUN>/repo\n"),
        ("fork wording unchanged", "**CodeGraph Status**\nCodeGraph not initialized", &subs, "**CodeGraph Status**\nCodeGraph not initialized\n"),
    ] {
        let got = normalise_text(input, literals);
        if got != expected {
            failures.push((name, got));
        }
    }
    assert_eq!(failures, vec![]);
}
