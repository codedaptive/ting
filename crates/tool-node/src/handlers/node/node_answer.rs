use std::cell::RefCell;

use serde_json::{Map, Value};

use ::server_core::protocol::ToolResult;
use ::shared::FileRecord;
use ::tool_support::checkpoint::BudgetedSync;
use ::tool_support::handlers::{
    one_state_text_with_folder, read_caught_up, read_moved_caught_up, required_string,
    OneStateAnswer,
};
use ::tool_support::project::IndexedProject;
use ::tool_support::tokens_saved::settled_files;

use super::file_view_parts::file_view_parts;
use super::js_whole_number::js_whole_number;
use super::node_parts::node_parts;
use super::read_node_args::read_node_args;

pub(crate) fn node_answer(
    project: &IndexedProject,
    args: &Map<String, Value>,
    offset: Option<f64>,
    fresh_sync: Option<BudgetedSync<'_>>,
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
    answer(project, fresh_sync, read.include_code, files, |p| {
        node_parts(p, &read, symbol)
    })
}

fn answer(
    project: &IndexedProject,
    fresh_sync: Option<BudgetedSync<'_>>,
    source: bool,
    files: &RefCell<Vec<String>>,
    read: impl FnMut(&IndexedProject) -> OneStateAnswer,
) -> ToolResult {
    let used_paths =
        |_: &str, used: &[FileRecord]| used.iter().map(|record| record.path.clone()).collect();
    files.replace(Vec::new());
    let result = if source {
        read_moved_caught_up(project, false, fresh_sync, read)
    } else {
        read_caught_up(project, false, fresh_sync, read)
            .map(|(outcome, stale, waiting)| (outcome, stale, None, waiting))
    };
    match result {
        Ok((outcome, stale, moved, waiting)) => {
            files.replace(settled_files(project, &outcome, used_paths));
            one_state_text_with_folder(outcome, &stale, moved.as_ref(), waiting)
        }
        Err(failure) => failure,
    }
}
