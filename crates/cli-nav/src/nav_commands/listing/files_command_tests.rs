// codechi:test rit
//! The fork's `files` body (`codegraph.ts:1975-2090` at `4fdda779`): nothing indexed and nothing matching are info answers (under `--json` nothing matching is the empty `files` list); a
//! set `--filter` is a path prefix and a set `--pattern` the fork's unanchored glob; `--json` wins over the
//! format; an unknown format is the tree; a set `--max-depth` is `parseInt`'s; every text answer ends with one blank
//! line, a `Stale:` line per listed file that differs on disk, and the `Index:` lines (SPEC-ting-server rule 53);
//! `--json` is one object of the `files` list and the state members. From an unfinished index both carry
//! `incomplete-index` alone, and from a finished one no completeness (rule 56). The fixtures finish their index job
//! unless a row says otherwise.

use super::files_command;
use crate::nav_commands::support::{empty_file_record, set_index_job, write_empty_files, NavArgs};
use ::cli_support::{Glyphs, ANSI_COLORS, UNICODE_GLYPHS as G};
use ::shared::{FileRecord, Language, PROGRAM_NAME};
use ::store::StateRead;
use ::tool_support::project::test_project::TestProject;
use serde_json::{json, Value};

fn color_files(format: &str) -> String {
    let p = project("nav-files-color", &[empty_file_record("a.ts", Language::Typescript, 2)]);
    set_index_job(p.root(), true);
    let project = p.open();
    let args = NavArgs { options: [("--format".into(), format.into())].into_iter().collect(), positionals: Vec::new() };
    let g = Glyphs { colors: ANSI_COLORS, ..G };
    let mut out = Vec::new();
    files_command(&project, &args, &g, &mut out, &mut Vec::new()).unwrap();
    project.close().unwrap();
    String::from_utf8(out).unwrap()
}

/// A `TestProject` indexing `files`, each written empty under its root.
fn project(label: &str, files: &[FileRecord]) -> TestProject {
    let p = TestProject::with_rows(label, &[], &[], files, false);
    write_empty_files(p.root(), files);
    p
}

/// The write count `p`'s index shows, read back.
fn writes(p: &TestProject) -> u64 {
    let opened = p.open();
    let StateRead::Read { states, .. } = opened.read_state(|_| Ok(())).unwrap() else { panic!("unsettled") };
    opened.close().unwrap();
    assert_eq!(states[0].recorded_revision, None);
    states[0].writes
}

/// The end of every text answer on a `TestProject` of `files`: the `Index:` line of the state read from the index of
/// one built as `run` builds it, finished and recording no revision, so no completeness line comes before it.
fn index(files: &[FileRecord]) -> String {
    let p = project("nav-files-index", files);
    set_index_job(p.root(), true);
    format!("Index: no revision write {}\n", writes(&p))
}

fn records() -> Vec<FileRecord> {
    vec![
        empty_file_record("src/a.ts", Language::Typescript, 2),
        empty_file_record("src/deep/b.ts", Language::Typescript, 1),
        empty_file_record("lib/c.py", Language::Python, 3),
    ]
}

fn run(files: &[FileRecord], options: &[(&str, &str)]) -> (i32, String) {
    let p = project("nav-files", files);
    set_index_job(p.root(), true);
    let project = p.open();
    let args = NavArgs {
        options: options.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
        positionals: Vec::new(),
    };
    let mut out = Vec::new();
    let status = files_command(&project, &args, &G, &mut out, &mut Vec::new()).unwrap();
    project.close().unwrap();
    (status, String::from_utf8(out).unwrap())
}

fn flat(paths: &[&str]) -> String {
    let lines: String = paths.iter().map(|p| format!("  {p}\n")).collect();
    format!("\nFiles ({}):\n\n{lines}\n{}", paths.len(), index(&records()))
}

fn answer(finished: bool, stale: bool, waiting: usize, options: &[(&str, &str)]) -> (String, u64, String) {
    let p = project("nav-files-state", &records());
    if waiting > 0 {
        p.leave_unfinished(waiting);
    } else {
        set_index_job(p.root(), finished);
    }
    if stale {
        std::fs::write(p.root().join("src/a.ts"), "export const edited = 1;\n").unwrap();
    }
    let project = p.open();
    let args = NavArgs { options: options.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(), positionals: Vec::new() };
    let mut out = Vec::new();
    files_command(&project, &args, &G, &mut out, &mut Vec::new()).unwrap();
    project.close().unwrap();
    (String::from_utf8(out).unwrap(), writes(&p), p.root().display().to_string())
}

mod integration {
    use super::*;

    #[test]
    fn zit_color_files_flat_header_and_metadata() {
        let index = index(&[empty_file_record("a.ts", Language::Typescript, 2)]);
        assert_eq!(color_files("flat"), format!("\x1b[1m\nFiles (1):\n\x1b[0m\n  a.ts \x1b[2m(typescript, 2 symbols)\x1b[0m\n\n{index}"));
    }

    #[test]
    fn zit_color_files_grouped_header_language_and_metadata() {
        let index = index(&[empty_file_record("a.ts", Language::Typescript, 2)]);
        assert_eq!(color_files("grouped"), format!("\x1b[1m\nFiles by Language (1 total):\n\x1b[0m\n\x1b[36mtypescript (1):\x1b[0m\n  a.ts \x1b[2m(2 symbols)\x1b[0m\n\n{index}"));
    }

    #[test]
    fn zit_color_files_tree_heading_and_metadata() {
        let index = index(&[empty_file_record("a.ts", Language::Typescript, 2)]);
        assert_eq!(color_files("tree"), format!("\x1b[1m\nProject Structure (1 files):\n\x1b[0m\n{}a.ts\x1b[2m (typescript, 2 symbols)\x1b[0m\n\n{index}", G.tree_last));
    }

    #[test]
    fn zit_color_files_empty_index_info() {
        let p = project("nav-files-empty-color", &[]);
        set_index_job(p.root(), true);
        let project = p.open();
        let args = NavArgs { options: Default::default(), positionals: Vec::new() };
        let g = Glyphs { colors: ANSI_COLORS, ..G };
        let mut out = Vec::new();
        files_command(&project, &args, &g, &mut out, &mut Vec::new()).unwrap();
        project.close().unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), format!("\x1b[34m{}\x1b[0m No files indexed. Run \"{PROGRAM_NAME} index\" first.\n\n{}", g.info, index(&[])));
    }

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
        let missing = "May be missing edges: the index's last build or sync did not finish in <root>, and a sync is finishing it\n";
        let listing = "\nFiles (3):\n\n  lib/c.py\n  src/a.ts\n  src/deep/b.ts\n\n";
        let rows: [(&str, bool, bool, usize, &str); 5] = [
            ("unfinished: the completeness line", false, false, 0, missing),
            ("finished: no completeness line and never Complete.", true, false, 0, ""),
            ("unfinished and stale: completeness, then the Stale line", false, true, 0, "May be missing edges: the index's last build or sync did not finish in <root>, and a sync is finishing it\nStale: src/a.ts\n"),
            ("finished and stale: the Stale line alone", true, true, 0, "Stale: src/a.ts\n"),
            ("waiting", false, false, 2, "May be missing edges: the index's last build or sync did not finish in <root>, and a sync is finishing it: 2 references wait for resolution\n"),
        ];
        for (name, finished, stale, waiting, end) in rows {
            let (text, count, root) = answer(finished, stale, waiting, &[("--format", "flat"), ("--no-metadata", "true")]);
            let end = end.replace("<root>", &root);
            assert_eq!(text, format!("{listing}{end}Index: no revision write {count}\n"), "{name}");
        }
        let json_rows: [(&str, bool, bool, usize, &[&str]); 5] = [
            ("unfinished", false, false, 0, &["files", "completeness", "indexState"]),
            ("finished", true, false, 0, &["files", "indexState"]),
            ("unfinished and stale", false, true, 0, &["files", "completeness", "indexState", "staleFiles"]),
            ("finished and stale", true, true, 0, &["files", "indexState", "staleFiles"]),
            ("waiting", false, false, 2, &["files", "completeness", "indexState"]),
        ];
        for (name, finished, stale, waiting, keys) in json_rows {
            let (out, count, root) = answer(finished, stale, waiting, &[("--json", "true")]);
            let value: Value = serde_json::from_str(&out).unwrap();
            assert_eq!(value.as_object().unwrap().keys().collect::<Vec<_>>(), keys, "{name}");
            let paths: Vec<&str> = value["files"].as_array().unwrap().iter().map(|f| f["path"].as_str().unwrap()).collect();
            assert_eq!(paths, ["lib/c.py", "src/a.ts", "src/deep/b.ts"], "{name}");
            if !finished {
                let detail = match waiting {
                    2 => format!("the index's last build or sync did not finish in {root}, and a sync is finishing it: 2 references wait for resolution"),
                    _ => format!("the index's last build or sync did not finish in {root}, and a sync is finishing it"),
                };
                assert_eq!(value["completeness"], json!({"complete": false, "reasons": [{"kind": "incomplete-index", "detail": detail}]}), "{name}");
            }
            assert_eq!((&value["indexState"][0]["revision"], &value["indexState"][0]["writes"]), (&Value::Null, &json!(count)), "{name}");
            if stale {
                assert_eq!(value["staleFiles"], json!(["src/a.ts"]), "{name}");
            }
        }
    }
}
