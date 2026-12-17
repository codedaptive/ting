use ::shared_model::FileRecord;
use ::shared_model::Language;
use ::tool_support_project::test_project::file_record;

use tool_nav_files::files::format_files_grouped;

#[test]
fn groups_by_language_most_files_first_ties_in_first_seen_order() {
    let records = vec![
        file_record("z.py", Language::Python, 1),
        file_record("b.rs", Language::Rust, 2),
        file_record("a.go", Language::Go, 3),
        file_record("a.rs", Language::Rust, 4),
    ];
    let files: Vec<&FileRecord> = records.iter().collect();
    assert_eq!(
        format_files_grouped(&files, true),
        "**Files by Language (4 total)**\n\n\
         **rust (2)**\n- a.rs (4 symbols)\n- b.rs (2 symbols)\n\n\
         **python (1)**\n- z.py (1 symbols)\n\n\
         **go (1)**\n- a.go (3 symbols)\n"
    );
    assert!(format_files_grouped(&files, false).contains("**go (1)**\n- a.go\n"));
}
