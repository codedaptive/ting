//! `StatusCliCommand`: the `status` command answered in the machine server (server spec rule 39).

use super::parse_status_args::parse_status_args;
use cli_index_report::read_status_facts;
use cli_index_report::render_status_json;
use cli_index_report::render_status_text;
use cli_index_report::StatusFacts;
use cli_index_report::with_index_facts;
use ::cli_support::{GlyphChoice, Glyphs, ASCII_GLYPHS};
use ::extract_base::EXTRACTION_VERSION;
use ::host_lock::writer::{is_rebuild_in_progress_at_path, read_index_identity_at_database, REBUILD_LOCK_FILE};
use ::index::read_index_status_facts;
use repo_state_freshness::count_changes_since_index;
use repo_state_worktrees::{detect_worktree_index_mismatch, WorktreeIndexMismatch};
use ::server_core::projects::ProjectHandle;
use shared_git::default_vcs;
use ::server_core::protocol::{CliCommand, CliCommandAnswer, CliCommandCall};
use ::store::location::{database_path_in, index_dir_in};
use ::store::{StateRead, StoreError, WAL_HEAL_THRESHOLD_BYTES};
use ::tool_support::completeness::{unsettled_json, unsettled_text};
use ::tool_support::project::{stat_index, with_indexed_project, IndexedProject};
use ::watcher::project_scan_config_in;
use std::io::{self, Write};
use std::path::Path;

/// The `status` command's `CliCommand`, registered under `status`.
pub struct StatusCliCommand;

impl CliCommand for StatusCliCommand {
    /// What `status_command` prints for the request's words, computed on the index at the call's `index_root` (the
    /// nearest initialized ancestor of the request's start, which the server picked) in the data folder the request
    /// names (`folder`, server spec rule 39), opened through the server's table: the statistics as text, or with `-j`
    /// one JSON line, naming the index state they were read from, exit 0; when the index changed during every try, the
    /// unsettled answer (`unsettled_text`, `unsettled_json`). The worktree mismatch is judged from the request's
    /// start; `indexPath` is the request's data folder under the root (`index_dir_in`), the folder it read.
    /// A parse error is its message on stderr, exit 1; a failure to read the glyphs, open or read the index, or write
    /// the report is `<err glyph> Failed to get status: <message>` on stderr, exit 1. Glyphs are the request's.
    fn answer(&self, call: &CliCommandCall<'_>) -> CliCommandAnswer {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit_code = answer_status(call, &mut out, &mut err);
        CliCommandAnswer {
            stdout: String::from_utf8_lossy(&out).into_owned(),
            stderr: String::from_utf8_lossy(&err).into_owned(),
            exit_code,
        }
    }
}

/// Reads the request's glyphs and words, opens the index root in the request's data folder and prints the report;
/// the exit code.
fn answer_status(call: &CliCommandCall<'_>, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let request = call.request;
    let g = match serde_json::from_value::<GlyphChoice>(request.glyphs.clone()) {
        Ok(choice) => choice.glyphs(),
        Err(error) => return failed(&ASCII_GLYPHS, err, &format!("invalid glyphs: {error}")),
    };
    let args = match parse_status_args(&request.args) {
        Ok(args) => args,
        Err(message) => {
            let _ = writeln!(err, "{message}");
            return 1;
        }
    };
    let project_path = &call.index_root;
    let mismatch = detect_worktree_index_mismatch(&default_vcs(), &request.start, project_path);
    let folder = request.folder.as_deref();
    let facts = call.projects.open_in(project_path, folder).and_then(|handle| {
        with_indexed_project(handle.as_ref(), |project| read_facts(project, project_path, folder, mismatch))
            .unwrap_or_else(|| Err(format!("the project at {} is not an indexed project", project_path.display())))
    });
    let written = facts.and_then(|read| write_answer(read, args.json, &g, out).map_err(|e| e.to_string()));
    match written {
        Ok(()) => 0,
        Err(message) => failed(&g, err, &message),
    }
}

/// The status of the index open at `project_path` from the data folder `folder` (None resolved per root, as
/// `index_dir_in` gives it), read within one state of the index (`read_state`, server spec rule 54): the
/// folder's path, its sizes, the changes since the index (the fork's unbounded `getChangedFiles`, walking the root
/// past that folder), the sidecar, whether a rebuild of the root is in progress in that same folder (its
/// `REBUILD_LOCK_FILE`, judged against its own database's identity: `is_rebuild_in_progress_at_path`) and the
/// extraction version, then the graph statistics (`read_status_facts`) and the index's status facts
/// (`read_index_status_facts`: build stamps, state, re-index advice, framework changes, health). A store error is its
/// Display text.
fn read_facts(
    project: &IndexedProject,
    project_path: &Path,
    folder: Option<&str>,
    mismatch: Option<WorktreeIndexMismatch>,
) -> Result<StateRead<StatusFacts>, String> {
    let index_path = index_dir_in(project_path, folder);
    let scan = project_scan_config_in(project.root(), &index_path.file_name().unwrap_or_default().to_string_lossy());
    let read = |project: &IndexedProject| -> Result<StatusFacts, StoreError> {
        let store = project.graph().store();
        let facts = StatusFacts {
            index_path: index_path.clone(),
            db_bytes: stat_index(project.db_path()).db_bytes,
            wal_bytes: store.wal_size_bytes(),
            wal_heal_threshold: *WAL_HEAL_THRESHOLD_BYTES,
            changes: count_changes_since_index(project.root(), store, &scan)?,
            search_sidecar: matches!(project.search().as_deref(), Ok(Some(_))),
            rebuild_in_progress: is_rebuild_in_progress_at_path(
                project_path,
                &index_path.join(REBUILD_LOCK_FILE),
                folder,
                || read_index_identity_at_database(&database_path_in(project_path, folder)),
            ),
            mismatch: mismatch.clone(),
            current_extraction_version: EXTRACTION_VERSION,
            version: env!("CARGO_PKG_VERSION").to_string(),
            project_path: project_path.to_path_buf(),
            ..Default::default()
        };
        let facts = read_status_facts(store, facts)?;
        Ok(with_index_facts(facts, read_index_status_facts(store, project.root())?))
    };
    project.read_state(read).map_err(|e| e.to_string())
}

/// The report of a settled read, its states in the facts (rule 53); or, when every try saw the index change, the
/// unsettled answer naming the last states seen (rule 54). Either ends with a newline.
fn write_answer(read: StateRead<StatusFacts>, json: bool, g: &Glyphs, out: &mut dyn Write) -> io::Result<()> {
    match read {
        StateRead::Read { value, states } => {
            let facts = StatusFacts { layer_states: states, ..value };
            if json {
                writeln!(out, "{}", render_status_json(&facts))
            } else {
                render_status_text(&facts, g, out)
            }
        }
        StateRead::Unsettled { states } if json => writeln!(out, "{}", unsettled_json(&states)),
        StateRead::Unsettled { states } => writeln!(out, "{}", unsettled_text(&states)),
    }
}

/// `<red err glyph> Failed to get status: <message>` on `err`; exit 1.
fn failed(g: &Glyphs, err: &mut dyn Write, message: &str) -> i32 {
    let _ = writeln!(err, "{} Failed to get status: {message}", g.colors.paint(g.colors.red, g.err));
    1
}
