//! The fork's `files` body (`codegraph.ts:1975-2090` at `4fdda779`): nothing indexed and nothing matching are info answers (under `--json` nothing matching is the empty `files` list); a
//! set `--filter` is a path prefix and a set `--pattern` the fork's unanchored glob; `--json` wins over the
//! format; an unknown format is the tree; a set `--max-depth` is `parseInt`'s; every text answer ends with one blank
//! line, a `Stale:` line per listed file that differs on disk, and the `Index:` lines (SPEC-ting-server rule 53);
//! `--json` is one object of the `files` list and the state members. From an unfinished index both carry
//! `incomplete-index` alone, and from a finished one no completeness (rule 56). The fixtures finish their index job
//! unless a row says otherwise.

use cli_nav_listing::files_command;
use cli_nav_support::NavArgs;
use ::cli_support_terminal::{UNICODE_GLYPHS as G};
use shared_model::{FileRecord, Language};
use shared::PROGRAM_NAME;
use graph_data::StateRead;
use project_fake::FakeProject;
use serde_json::{json, Value};

/// A `FakeProject` indexing `files`, each written empty under its root.
fn project(label: &str, files: &[FileRecord]) -> FakeProject {
    let mut p = FakeProject::seeded(label, &graph_data::StoreBatch {
        nodes: &[], edges: &[], files: files, references: &[],
    }, 1, false).unwrap();
    for file in files { p.put(&file.path, ""); }
    p
}

/// The write count `p`'s index shows, read back.
fn writes(p: &FakeProject) -> u64 {
    let StateRead::Read { states, .. } = (p as &dyn tool_protocol::ProjectHandle).read_state(|_| Ok(())).unwrap() else { panic!("unsettled") };

    assert_eq!(states[0].recorded_revision, None);
    states[0].writes
}

/// The end of every text answer on a `FakeProject` of `files`: the `Index:` line of the state read from the index of
/// one built as `run` builds it, finished and recording no revision, so no completeness line comes before it.
fn index(files: &[FileRecord]) -> String {
    let p = project("nav-files-index", files);
    format!("Index: no revision write {}\n", writes(&p))
}

fn records() -> Vec<FileRecord> {
    vec![
        project_fake::record("src/a.ts", Language::Typescript, "", 2),
        project_fake::record("src/deep/b.ts", Language::Typescript, "", 1),
        project_fake::record("lib/c.py", Language::Python, "", 3),
    ]
}

fn run(files: &[FileRecord], options: &[(&str, &str)]) -> (i32, String) {
    let p = project("nav-files", files);
    let project = &p;
    let args = NavArgs {
        options: options.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
        positionals: Vec::new(),
    };
    let mut out = Vec::new();
    let status = files_command(project, &args, &G, &mut out, &mut Vec::new()).unwrap();

    (status, String::from_utf8(out).unwrap())
}

fn flat(paths: &[&str]) -> String {
    let lines: String = paths.iter().map(|p| format!("  {p}\n")).collect();
    format!("\nFiles ({}):\n\n{lines}\n{}", paths.len(), index(&records()))
}

/// One answer of `files_command` with `options` on a project of `records()` whose index job is `finished` or not, and
/// whose `src/a.ts` differs on disk when `stale`; with the write count its index shows.
fn answer(finished: bool, stale: bool, options: &[(&str, &str)]) -> (String, u64) {
    let mut p = project("nav-files-state", &records());
    if !finished { p.stamp(graph_data::status::INDEX_INCOMPLETE_KEY, "1000"); }
    if stale {
        p.put("src/a.ts", "export const edited = 1;\n");
    }
    let project = &p;
    let args = NavArgs { options: options.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(), positionals: Vec::new() };
    let mut out = Vec::new();
    files_command(project, &args, &G, &mut out, &mut Vec::new()).unwrap();

    (String::from_utf8(out).unwrap(), writes(&p))
}

#[path = "file_listing.rs"]
mod file_listing;
