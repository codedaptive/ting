// codechi:test rit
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

use ::cli::registry::tool_registry;
use ::index::index_repo;
use ::index::IndexOptions;
use ::index::INDEXED_WITH_EXTRACTION_VERSION_KEY;
use ::index::INDEXED_WITH_VERSION_KEY;
use ::search::search::corpus::SearchWriter;
use ::server_core::anchor::RepoAnchor;
use ::server_core::projects::OpenProjects;
use ::server_core::projects::ProjectOpener;
use ::server_core::protocol::ToolCall;
use ::server_core::protocol::ToolResult;
use ::shared::locale_compare;
use ::shared::test_support::TempDir;
use ::shared::FileRecord;
use ::shared::PROGRAM_NAME;
use ::store::location::database_path;
use ::store::Store;
use ::tool_support::project::open_indexed_project;
use serde_json::{json, Value};

use super::indexed_repo::fixture_slot::{fixture_slot, FixtureSlot};
use super::tool_status_changes::status_calls::status_calls;

struct Indexed {
    dir: TempDir,
    projects: Arc<OpenProjects>,
    files: Vec<FileRecord>,
    _slot: FixtureSlot<'static>,
}

fn write(root: &Path, path: &str, text: &str) {
    let full = root.join(path);
    std::fs::create_dir_all(full.parent().unwrap()).unwrap();
    std::fs::write(full, text).unwrap();
}

fn indexed(label: &str) -> Indexed {
    let slot = fixture_slot();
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
        _slot: slot,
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

#[test]
fn rit_status_is_the_forks_heading_counts_and_sections() {
    let repo = indexed("status");
    let _status = status_calls();
    let text = repo.text("status", json!({}));
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[..2], ["**Ting Status**", ""]);
    assert_eq!(lines[2], format!("**Files indexed:** {}", repo.files.len()));
    assert!(lines[3].starts_with("**Total nodes:** "));
    assert!(lines[4].starts_with("**Total edges:** "));
    assert!(lines[5].starts_with("**Database size:** ") && lines[5].ends_with(" MB"));
    assert_eq!(
        lines[6],
        "**Latest file indexed:** 2025-10-31T12:14:56.789Z"
    );
    assert!(lines[7].starts_with("**Changes since index:** "));
    assert_eq!(
        lines[8],
        "**Backend:** PersistenceKit (SQLite) — full WAL + search sidecar"
    );
    assert_eq!(
        lines[9],
        format!(
            "**Index built with:** Ting v{} (extraction 28)",
            env!("CARGO_PKG_VERSION")
        )
    );
    assert_eq!(
        lines[10],
        format!(
            "**Running Ting:** v{} (extraction 28)",
            env!("CARGO_PKG_VERSION")
        )
    );
    assert_eq!(lines[11], "**Re-index recommended:** no");
    assert_eq!(lines[12], "**Journal mode:** wal (concurrent reads safe)");
    let kinds = lines
        .iter()
        .position(|l| *l == "**Nodes by Kind:**")
        .unwrap();
    let languages = lines.iter().position(|l| *l == "**Languages:**").unwrap();
    assert_eq!(lines[kinds - 1], "");
    let kind_lines = &lines[kinds + 1..languages - 1];
    assert!(kind_lines
        .iter()
        .any(|l| *l == format!("- file: {}", repo.files.len())));
    let names: Vec<&str> = kind_lines
        .iter()
        .map(|l| l[2..].split(':').next().unwrap())
        .collect();
    let mut sorted = names.clone();
    sorted.sort();
    assert_eq!(names, sorted);
    assert_eq!(
        lines[languages + 1..],
        [
            "- python: 1",
            "- rust: 3",
            "",
            "**Lineage:** not read (no registry, another format, or busy)",
            "",
            "Index: no revision write 1",
        ]
    );
}

/// No golden holds a stale index; the asserted lines are the fork's MCP `handleStatus` text (`4fdda779`,
/// `src/mcp/tools.ts`:9577-9579) for an index stamped as built by v1.2.3 with extraction 27, with the program name in
/// the re-index hint replaced by `PROGRAM_NAME`. The stored version differs from the running one, so the
/// `Index built with` line can only pass when it is read from the stamp.
#[test]
fn rit_status_is_the_forks_stale_index_build_and_recommendation() {
    let repo = indexed("stale-status");
    let writer = Store::open_writer(&database_path(repo.root())).unwrap();
    writer
        .set_metadata(INDEXED_WITH_EXTRACTION_VERSION_KEY, "27", 1)
        .unwrap();
    writer
        .set_metadata(INDEXED_WITH_VERSION_KEY, "1.2.3", 1)
        .unwrap();
    writer.close().unwrap();
    let _status = status_calls();
    let text = repo.text("status", json!({}));
    assert!(
        text.lines()
            .any(|line| line == "**Index built with:** Ting v1.2.3 (extraction 27)"),
        "{text}"
    );
    assert!(
        text.lines().any(|line| line
            == format!(
                "**Running Ting:** v{} (extraction 28)",
                env!("CARGO_PKG_VERSION")
            )),
        "{text}"
    );
    let reindex_hint =
        format!("**Re-index recommended:** yes — the user can run `{PROGRAM_NAME} index`");
    assert!(text.lines().any(|line| line == reindex_hint), "{text}");
}

#[test]
fn rit_files_flat_under_a_directory_lists_its_files_with_metadata() {
    // The query of golden files/queuekit-flat.txt (`files --filter <dir> --format flat`).
    let repo = indexed("flat");
    let text = repo.text("files", json!({"path": "src", "format": "flat"}));
    let mut paths = ["src/cli/MainCommand.rs", "src/lib.rs", "src/shape.rs"];
    paths.sort_by(|a, b| locale_compare(a, b));
    let mut expected = vec!["**Files (3)**".to_string(), String::new()];
    for path in paths {
        let record = repo.record(path);
        expected.push(format!("- {path} (rust, {} symbols)", record.node_count));
    }
    assert_eq!(text, format!("{}\n\nIndex: no revision write 1", expected.join("\n")));
}

#[test]
fn rit_files_grouped_puts_the_largest_language_first() {
    // The query of golden files/queuekit-grouped.txt (`files --filter <dir> --format grouped`).
    let repo = indexed("grouped");
    let text = repo.text("files", json!({"format": "grouped"}));
    let gen = repo.record("tools/gen.py").node_count;
    assert!(text.starts_with(
        "**Files by Language (4 total)**\n\n**rust (3)**\n- src/cli/MainCommand.rs ("
    ));
    assert!(
        text.ends_with(&format!("**python (1)**\n- tools/gen.py ({gen} symbols)\n\n\nIndex: no revision write 1")),
        "{text}"
    );
}

#[test]
fn rit_files_tree_under_a_directory_draws_it_from_the_root() {
    // The query of golden files/rust-cli-tree.txt (`files --filter <dir> --format tree`).
    let repo = indexed("tree");
    let text = repo.text("files", json!({"path": "./src/"}));
    let main = repo.record("src/cli/MainCommand.rs").node_count;
    let lib = repo.record("src/lib.rs").node_count;
    let shape = repo.record("src/shape.rs").node_count;
    let expected = format!(
        "**Project Structure (3 files)**\n\
         \n\
         └── src\n    \
         ├── cli\n    \
         │   └── MainCommand.rs (rust, {main} symbols)\n    \
         ├── lib.rs (rust, {lib} symbols)\n    \
         └── shape.rs (rust, {shape} symbols)\n\nIndex: no revision write 1"
    );
    assert_eq!(text, expected);
}

#[test]
fn rit_files_pattern_keeps_the_matching_paths() {
    // The query of golden files/command-pattern.txt (`files --filter <dir> --pattern **/*Command.rs --format flat`).
    let repo = indexed("pattern");
    let text = repo.text(
        "files",
        json!({"path": "src", "pattern": "**/*Command.rs", "format": "flat"}),
    );
    let main = repo.record("src/cli/MainCommand.rs").node_count;
    assert_eq!(
        text,
        format!("**Files (1)**\n\n- src/cli/MainCommand.rs (rust, {main} symbols)\n\nIndex: no revision write 1")
    );
    let none = repo.text("files", json!({"path": "docs"}));
    assert_eq!(none, "No files found matching the criteria.\n\nIndex: no revision write 1");
}

#[test]
fn rit_one_table_holds_one_project_for_both_tools() {
    let repo = indexed("shared");
    let _status = status_calls();
    repo.call("status", json!({}));
    repo.call("files", json!({}));
    let roots: Vec<PathBuf> = repo.projects.roots();
    assert_eq!(roots, [repo.root().to_path_buf()]);
}
