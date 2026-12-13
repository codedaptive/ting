//! Each side's substitutions: the run's paths for both; the known-differences mappings and then the output text strips for
//! Tessera's alone, after the paths.

use crate::normalise_text::normalise_text;
use crate::output_text_strips::output_text_strips;
use crate::side_substitutions::side_substitutions;

const SUBST: &str = "<RUN>\t/w/run\n";

fn the_forks_side_gets_the_paths_alone() {
    assert_eq!(
        side_substitutions(SUBST, "fork").unwrap(),
        vec![("/w/run".to_string(), "<RUN>".to_string())]
    );
}

fn tesseras_side_gets_the_r1_mappings_after_the_paths() {
    let subs = side_substitutions(SUBST, "tessera").unwrap();
    assert_eq!(subs[0], ("/w/run".to_string(), "<RUN>".to_string()));
    assert!(subs[1..].contains(&("ccting.db".to_string(), "codegraph.db".to_string())));
    assert!(subs[1..].contains(&("tessera ".to_string(), "codegraph ".to_string())));
    assert!(subs[1..].contains(&("ccting ".to_string(), "codegraph ".to_string())));
    let db = ::store_location::DATABASE_FILENAME;
    let status = format!("**Ting Status**\nIndex: /w/run/repo/.ccting/{db}");
    assert_eq!(
        normalise_text(&status, &subs),
        "**CodeGraph Status**\nIndex: <RUN>/repo/.codegraph/codegraph.db\n"
    );
    let fork = side_substitutions(SUBST, "fork").unwrap();
    assert_eq!(
        normalise_text(&status, &fork),
        format!("**Ting Status**\nIndex: <RUN>/repo/.ccting/{db}\n")
    );
}

fn zit_tesseras_side_ends_with_the_output_text_strips_and_the_forks_lacks_them() {
    let strips = output_text_strips();
    let tessera = side_substitutions(SUBST, "tessera").unwrap();
    let fork = side_substitutions(SUBST, "fork").unwrap();
    assert!(tessera.ends_with(&strips));
    assert!(strips.iter().all(|strip| !fork.contains(strip)));
}

fn zit_tessera_hints_normalise_ts_and_ccting_without_changing_other_text() {
    let subs = side_substitutions(SUBST, "tessera").unwrap();
    for (input, expected) in [
        ("Run `ts sync` after changing files.", "Run `codegraph sync` after changing files.\n"),
        ("Run \"ts init -i\" in this worktree", "Run \"codegraph init -i\" in this worktree\n"),
        ("Run `tessera sync`", "Run `codegraph sync`\n"),
        ("Run `ccting sync`", "Run `codegraph sync`\n"),
        ("Run \"ccting init -i\" in this worktree", "Run \"codegraph init -i\" in this worktree\n"),
        ("src/app.ts ", "src/app.ts\n"),
        ("foo.ts", "foo.ts\n"),
        ("hints ", "hints\n"),
        ("imports ", "imports\n"),
        ("counts", "counts\n"),
        ("codegraph_ts", "codegraph_ts\n"),
        ("No hint here.", "No hint here.\n"),
    ] {
        assert_eq!(normalise_text(input, &subs), expected, "input: {input:?}");
    }
    let fork = side_substitutions(SUBST, "fork").unwrap();
    assert!(!fork.contains(&("\\<ts ".into(), "codegraph ".into())));
    assert!(!fork.contains(&("ccting ".into(), "codegraph ".into())));
}

fn tesseras_backend_is_normalised_but_other_status_lines_are_unchanged() {
    let subs = side_substitutions(SUBST, "tessera").unwrap();
    let pair = (
        "**Backend:** PersistenceKit (SQLite) — full WAL + search sidecar".to_string(),
        "**Backend:** node:sqlite (Node built-in) — full WAL + FTS5".to_string(),
    );
    assert!(!side_substitutions(SUBST, "fork").unwrap().contains(&pair));
    assert!(subs.contains(&pair));
    assert_eq!(
        normalise_text(
            "**Backend:** PersistenceKit (SQLite) — full WAL + search sidecar\n**Total nodes:** 71689\n**Journal mode:** wal (concurrent reads safe)\n",
            &subs,
        ),
        "**Backend:** node:sqlite (Node built-in) — full WAL + FTS5\n**Total nodes:** 71689\n**Journal mode:** wal (concurrent reads safe)\n"
    );
}

case_table! {
    the_forks_side_gets_the_paths_alone,
    tesseras_side_gets_the_r1_mappings_after_the_paths,
    zit_tesseras_side_ends_with_the_output_text_strips_and_the_forks_lacks_them,
    zit_tessera_hints_normalise_ts_and_ccting_without_changing_other_text,
    tesseras_backend_is_normalised_but_other_status_lines_are_unchanged,
}
