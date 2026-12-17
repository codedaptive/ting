// codechi:test rit
use ::shared::FileRecord;
use ::shared::Language;
use ::tool_support::project::test_project::file_record;

use super::format_files_tree::format_files_tree;

fn records() -> Vec<FileRecord> {
    vec![
        file_record("config.yaml", Language::Yaml, 1),
        file_record("src/main.rs", Language::Rust, 6),
        file_record("src/cmd/db.rs", Language::Rust, 20),
        file_record("src/cmd/Drain.rs", Language::Rust, 10),
        file_record("build.rs", Language::Rust, 2),
    ]
}

#[test]
fn draws_directories_first_then_files_each_by_name() {
    let records = records();
    let files: Vec<&FileRecord> = records.iter().collect();
    let expected = "**Project Structure (5 files)**\n\
        \n\
        ├── src\n\
        │   ├── cmd\n\
        │   │   ├── db.rs (rust, 20 symbols)\n\
        │   │   └── Drain.rs (rust, 10 symbols)\n\
        │   └── main.rs (rust, 6 symbols)\n\
        ├── build.rs (rust, 2 symbols)\n\
        └── config.yaml (yaml, 1 symbols)";
    assert_eq!(format_files_tree(&files, true, None), expected);
}

#[test]
fn max_depth_leaves_out_deeper_entries_and_metadata_can_be_off() {
    let records = records();
    let files: Vec<&FileRecord> = records.iter().collect();
    let expected = "**Project Structure (5 files)**\n\
        \n\
        ├── src\n\
        ├── build.rs\n\
        └── config.yaml";
    assert_eq!(format_files_tree(&files, false, Some(1.0)), expected);
    assert_eq!(
        format_files_tree(&files, true, Some(f64::NAN)),
        format_files_tree(&files, true, None)
    );
    let one_and_a_half = format_files_tree(&files, true, Some(1.5));
    assert!(!one_and_a_half.contains("│   ├── cmd"));
}
