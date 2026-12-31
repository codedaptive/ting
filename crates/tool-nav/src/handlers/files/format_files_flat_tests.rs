// codechi:test rit
use ::shared::FileRecord;
use ::shared::Language;
use ::tool_support::project::test_project::file_record;

use super::format_files_flat::format_files_flat;

fn records() -> Vec<FileRecord> {
    vec![
        file_record("b.rs", Language::Rust, 2),
        file_record("A.rs", Language::Rust, 1),
        file_record("a_b.py", Language::Python, 1),
        file_record("a.rs", Language::Rust, 4),
    ]
}

#[test]
fn lists_every_file_by_locale_order_with_its_metadata() {
    let records = records();
    let files: Vec<&FileRecord> = records.iter().collect();
    assert_eq!(
        format_files_flat(&files, true),
        "**Files (4)**\n\n\
         - a_b.py (python, 1 symbols)\n\
         - a.rs (rust, 4 symbols)\n\
         - A.rs (rust, 1 symbols)\n\
         - b.rs (rust, 2 symbols)"
    );
    assert_eq!(
        format_files_flat(&files, false),
        "**Files (4)**\n\n- a_b.py\n- a.rs\n- A.rs\n- b.rs"
    );
}
