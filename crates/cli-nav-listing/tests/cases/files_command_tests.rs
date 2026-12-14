//! The fork's `files` body (`codegraph.ts:1975-2090` at `4fdda779`): nothing indexed and nothing matching are info answers (under `--json` nothing matching is the empty `files` list); a
//! set `--filter` is a path prefix and a set `--pattern` the fork's unanchored glob; `--json` wins over the
//! format; an unknown format is the tree; a set `--max-depth` is `parseInt`'s; every text answer ends with one blank
//! line, a `Stale:` line per listed file that differs on disk, and the `Index:` lines (SPEC-ting-server rule 53);
//! `--json` is one object of the `files` list and the state members. From an unfinished index both carry
//! `incomplete-index` alone, and from a finished one no completeness (rule 56). The fixtures finish their index job
//! unless a row says otherwise.

use cli_nav_listing::files_command;
use cli_nav_support::{empty_file_record, set_index_job, write_empty_files, NavArgs};
use ::cli_support::{UNICODE_GLYPHS as G};
use ::shared::{FileRecord, Language, PROGRAM_NAME};
use graph_data::StateRead;
use ::tool_support_project::test_project::TestProject;
use serde_json::{json, Value};

/// A `TestProject` indexing `files`, each written empty under its root.
fn project(label: &str, files: &[FileRecord]) -> TestProject {
    let p = TestProject::with_rows(label, &[], &[], files, false);
    write_empty_files(p.root(), files);
    p
}

/// The write count `p`'s index shows, read back.
fn writes(p: &TestProject) -> u64 {
    let opened = p.open();
    let StateRead::Read { states, .. } = (&opened as &dyn tool_protocol::ProjectHandle).read_state(|_| Ok(())).unwrap() else { panic!("unsettled") };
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

/// One answer of `files_command` with `options` on a project of `records()` whose index job is `finished` or not, and
/// whose `src/a.ts` differs on disk when `stale`; with the write count its index shows.
fn answer(finished: bool, stale: bool, options: &[(&str, &str)]) -> (String, u64) {
    let p = project("nav-files-state", &records());
    set_index_job(p.root(), finished);
    if stale {
        std::fs::write(p.root().join("src/a.ts"), "export const edited = 1;\n").unwrap();
    }
    let project = p.open();
    let args = NavArgs { options: options.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(), positionals: Vec::new() };
    let mut out = Vec::new();
    files_command(&project, &args, &G, &mut out, &mut Vec::new()).unwrap();
    project.close().unwrap();
    (String::from_utf8(out).unwrap(), writes(&p))
}

#[path = "file_listing.rs"]
mod file_listing;
