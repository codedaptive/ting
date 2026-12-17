//! `node_answer`: a `node` answer, caught up once when it used a stale file or, for an answer that shows
//! source, when the folder's revision moved.

use tool_protocol::ProjectHandle;
use std::cell::RefCell;

use serde_json::{Map, Value};

use ::tool_protocol::{FreshSync, ToolResult};
use ::shared_model::FileRecord;
use ::tool_support_answers::{
    one_state_text, one_state_text_with_folder, read_caught_up, read_moved_caught_up, OneStateAnswer,
};
use ::tool_support_arguments::required_string;
use ::tool_support_savings::settled_files;

use tool_node_file::file_view_parts;
use super::js_whole_number::js_whole_number;
use super::node_parts::node_parts;
use super::read_node_args::read_node_args;

/// The fork's `handleNode`, with `offset` (a JavaScript number) kept only above 0 and floored (`js_whole_number`;
/// `Infinity` stays). A `file` with no `symbol` is the file mode (`file_view_parts`). Otherwise `symbol` is required
/// (as given, untrimmed): a missing or empty one is refused before any read, with no `Index:` line. Either mode is
/// read in one state of the index (SPEC-codegraph-server rules 53-55): when that read used a file that differs on
/// disk and `fresh_sync` is lent, the root is caught up once and the answer is a single re-read, whose own `Stale:`
/// lines list a file the catch-up did not bring level (`read_caught_up`, `one_state_text`). An answer that shows source
/// (the file mode without `symbolsOnly`, the symbol mode with `includeCode`) is also caught up once when the folder's
/// checked-out revision moved from the one the index records (never while the index is copied in), and when the
/// re-read still shows it moved, its `Stale:` lines add the used files that differ since the recorded revision and a
/// `Folder: <revision>` line names the folder's own revision (`read_moved_caught_up`, `one_state_text_with_folder`).
/// The answer ends with a blank line, those `Stale:` lines, that `Folder:` line and the `Index:` lines. A store read
/// that failed, other than for a stale layer (`stale_layer_answer`'s guidance), is the fork's tool failure, with no
/// `Index:` line. `files` is set, for the tokens-saved estimate (server spec rule 25), to the paths of the settled
/// answer's used records (the file shown, in the file mode), in their order (`settled_files`); an unsettled read, a
/// failed one, the catch-up guidance and a failed store read leave it empty.
pub(crate) fn node_answer(
    project: &dyn ProjectHandle,
    args: &Map<String, Value>,
    offset: Option<f64>,
    fresh_sync: Option<&dyn FreshSync>,
    files: &RefCell<Vec<String>>,
) -> ToolResult {
    let read = read_node_args(args);
    if read.symbol.is_empty() {
        if let Some(file) = read.file.as_deref() {
            let offset = js_whole_number(offset);
            return answer(project, fresh_sync, !read.symbols_only, files, |p| {
                file_view_parts(p, file, offset, read.limit, read.symbols_only)
            });
        }
    }
    let symbol = match required_string(args, "symbol") {
        Ok(symbol) => symbol,
        Err(refused) => return refused,
    };
    answer(project, fresh_sync, read.include_code, files, |p| node_parts(p, &read, symbol))
}

/// `read`'s answer: with `source`, as `read_moved_caught_up` reads it and `one_state_text_with_folder` gives it;
/// without, as `read_caught_up` reads it and `one_state_text` gives it. `files` gets the paths of the settled
/// answer's used records, in their order (`settled_files`), or none.
fn answer(
    project: &dyn ProjectHandle,
    fresh_sync: Option<&dyn FreshSync>,
    source: bool,
    files: &RefCell<Vec<String>>,
    read: impl FnMut(&dyn ProjectHandle) -> OneStateAnswer,
) -> ToolResult {
    let used_paths = |_: &str, used: &[FileRecord]| used.iter().map(|record| record.path.clone()).collect();
    files.replace(Vec::new());
    if !source {
        return match read_caught_up(project, false, fresh_sync, read) {
            Ok((outcome, stale)) => {
                files.replace(settled_files(project, &outcome, used_paths));
                one_state_text(outcome, &stale)
            }
            Err(failure) => failure,
        };
    }
    match read_moved_caught_up(project, false, fresh_sync, read) {
        Ok((outcome, stale, moved)) => {
            files.replace(settled_files(project, &outcome, used_paths));
            one_state_text_with_folder(outcome, &stale, moved.as_ref())
        }
        Err(failure) => failure,
    }
}
