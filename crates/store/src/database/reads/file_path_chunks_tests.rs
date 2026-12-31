use persistence_kit::StoragePredicate;

use super::file_path_chunks::file_path_chunks;

#[test]
fn distinct_files_are_bound_in_groups_of_five_hundred() {
    let mut files: Vec<_> = (0..501).map(|i| format!("{i}.rs")).collect();
    files.push("0.rs".into());
    let sizes: Vec<_> = file_path_chunks("nodes", &files).into_iter().map(|predicate| {
        let StoragePredicate::In(_, paths) = predicate else { panic!("expected IN") };
        paths.len()
    }).collect();
    assert_eq!(sizes, [500, 1]);
    assert!(file_path_chunks("nodes", &[]).is_empty());
}
