use super::*;

pub(super) fn rit_files_flat_under_a_directory_lists_its_files_with_metadata() {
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

pub(super) fn rit_files_grouped_puts_the_largest_language_first() {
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

pub(super) fn rit_files_tree_under_a_directory_draws_it_from_the_root() {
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

pub(super) fn rit_files_pattern_keeps_the_matching_paths() {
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

pub(super) fn rit_one_table_holds_one_project_for_both_tools() {
    let repo = indexed("shared");
    let _status = status_calls();
    repo.call("status", json!({}));
    repo.call("files", json!({}));
    let roots: Vec<PathBuf> = repo.projects.roots();
    assert_eq!(roots, [repo.root().to_path_buf()]);
}
