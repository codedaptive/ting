//! `status` and `files` end to end: a small repository indexed by sync's `index_repo` (with a
//! search sidecar), opened by the server's open-project table through `open_indexed_project`, and called through
//! the registered tools' bare `Tool::call` entry; status calls share a lock through measurement cleanup.
//!
//! The answers are compared with the fork's MCP form (`handleStatus`, `handleFiles` in tools.ts at 4fdda779): its
//! headings, line shapes, orders and texts. The parity goldens that run the same queries,
//! `crates/tessera/tests/parity/golden/fork-mcp/status/text.txt` and
//! `crates/tessera/tests/parity/golden/fork-mcp/files/*.txt`, are the fork's MCP answers; each test names the golden
//! (under `golden/fork-mcp/`) whose query it runs.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use ::cli_registry::tool_registry;
use ::index_build::index_repo;
use ::index_types::IndexOptions;
use ::index_git::INDEXED_WITH_EXTRACTION_VERSION_KEY;
use ::index_git::INDEXED_WITH_VERSION_KEY;
use ::search_writer::SearchWriter;
use ::root_api::RepoAnchor;
use ::server_core_projects::projects::OpenProjects;
use ::server_core_projects::projects::ProjectOpener;
use ::tool_protocol::ToolCall;
use ::tool_protocol::ToolResult;
use ::shared_text::locale_compare;
use ::shared::test_support::TempDir;
use ::shared_model::FileRecord;
use ::shared::PROGRAM_NAME;
use ::store_location::database_path;
use ::store_handle::Store;
use ::tool_support_project::open_indexed_project;
use serde_json::{json, Value};

use super::tool_status_changes::status_calls::status_calls;

/// A repository root, indexed, and the server's table over it.
struct Indexed {
    dir: TempDir,
    projects: Arc<OpenProjects>,
    files: Vec<FileRecord>,
}

fn write(root: &Path, path: &str, text: &str) {
    let full = root.join(path);
    std::fs::create_dir_all(full.parent().unwrap()).unwrap();
    std::fs::write(full, text).unwrap();
}

fn indexed(label: &str) -> Indexed {
    let dir = TempDir::new(&format!("tool-status-files-{label}"));
    let root = &dir.path;
    write(root, "src/lib.rs", "pub mod shape;\npub fn area(r: f64) -> f64 { helper(r) * r }\nfn helper(r: f64) -> f64 { r }\n");
    write(root, "src/shape.rs", "pub struct Circle { pub r: f64 }\nimpl Circle { pub fn new(r: f64) -> Self { Circle { r } } }\n");
    write(root, "src/cli/MainCommand.rs", "pub fn run() {}\n");
    write(root, "tools/gen.py", "def generate():\n    return 1\n");
    let db = database_path(root);
    let store = Store::open_writer(&db).unwrap();
    let mut sidecar = SearchWriter::open(&db).unwrap();
    let options = IndexOptions {
        threads: 1,
        indexed_at: Some(1_761_912_896_789),
        ..IndexOptions::default()
    };
    let result = index_repo(root, &store, &options, &mut sidecar, &mut |_| {}, None).unwrap();
    assert!(result.success);
    let files = store.all_files().unwrap();
    store.close().unwrap();
    let opener: ProjectOpener = Arc::new(open_indexed_project);
    let projects = Arc::new(OpenProjects::new(opener, None));
    Indexed {
        dir,
        projects,
        files,
    }
}

impl Indexed {
    fn root(&self) -> &Path {
        &self.dir.path
    }

    fn call(&self, tool: &str, args: Value) -> ToolResult {
        let Value::Object(args) = args else {
            panic!("not an object")
        };
        let call = ToolCall {
            project_path: self.root().to_path_buf(),
            focus: Vec::new(),
            args,
            anchor: RepoAnchor {
                launch_dir: self.root().to_path_buf(),
                root: self.root().to_path_buf(),
                common_dir: None,
            },
            projects: self.projects.clone(),
        };
        let result = tool_registry().get(tool).unwrap().call(&call).unwrap();
        assert!(!result.is_error, "{}", result.content[0].text);
        assert_eq!(result.content.len(), 1);
        result
    }

    fn text(&self, tool: &str, args: Value) -> String {
        self.call(tool, args).content[0].text.clone()
    }

    fn record(&self, path: &str) -> &FileRecord {
        self.files.iter().find(|f| f.path == path).unwrap()
    }
}

mod status;
use status::*;

mod files;
use files::*;

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_status_is_the_forks_heading_counts_and_sections,
        rit_status_is_the_forks_stale_index_build_and_recommendation,
        rit_files_flat_under_a_directory_lists_its_files_with_metadata,
        rit_files_grouped_puts_the_largest_language_first,
        rit_files_tree_under_a_directory_draws_it_from_the_root,
        rit_files_pattern_keeps_the_matching_paths,
        rit_one_table_holds_one_project_for_both_tools,
    );
}
