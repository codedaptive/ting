use std::collections::HashMap;
use std::path::Path;

use graph_api::FileWrites;
use graph_data::StoreBatch;
use graph_memory::MemoryGraph;
use shared_model::Language;
use source_memory::MemorySource;
use tool_support_folder::size_exceeded_not_indexed_count;

#[test]
fn counts_oversize_source_files_only() {
    let root = Path::new("/nonexistent/counts_oversize_source_files_only");
    let tmpl = HashMap::from([(".tmpl".to_string(), Language::Typescript)]);
    let rows: [(&str, Option<&HashMap<String, Language>>, &[&str], usize); 8] = [
        ("empty", None, &[], 0),
        ("a parsed extension", None, &["src/big.rs"], 1),
        ("a text file", None, &["notes/big.txt"], 0),
        ("a Linguist-only programming extension", None, &["src/big.zig"], 1),
        ("a Play routes file", None, &["conf/routes"], 1),
        ("mixed", None, &["a.rs", "b.txt", "c.zig", "d.json"], 2),
        ("a custom extension, mapped", Some(&tmpl), &["templates/page.tmpl"], 1),
        ("a custom extension, not mapped", None, &["templates/page.tmpl"], 0),
    ];
    let mut failures = Vec::new();
    for (case, overrides, paths, expected) in rows {
        let files = MemoryGraph::default();
        let rows: Vec<_> = paths.iter().map(|path| crate::issue(path, "size_exceeded")).collect();
        files.write_batch(&StoreBatch { files: &rows, ..Default::default() }).unwrap();
        match size_exceeded_not_indexed_count(&files, overrides, root, &MemorySource::default()) {
            Ok(actual) if actual == expected => {}
            other => failures.push(format!("{case}: expected {expected}, got {other:?}")),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
