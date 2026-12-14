//! `call_data_folder`: the data folder a tool call opens its index root in (grep also picks in it).

use tool_protocol::Projects;
use std::path::Path;

/// The data folder a tool call uses (server spec rule 39): on a CLI call (`cli_index_root` is `Some`), the folder
/// the CLI's raw data-folder variable (`CCTING_DIR`) names,
/// `cli_folder`, where `None` is the store's default folder at each root; on any other
/// call, the server's own folder (`server_data_folder`), whatever `cli_folder` holds.
pub fn call_data_folder(projects: &dyn Projects, cli_index_root: Option<&Path>, cli_folder: Option<&str>) -> Option<String> {
    match cli_index_root {
        Some(_) => cli_folder.map(str::to_string),
        None => projects.data_folder(),
    }
}
