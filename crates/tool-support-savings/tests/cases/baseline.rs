use savings_fake::TestSavings;
use source_memory::MemorySource;
use tool_support_savings::count_tokens_saved;
#[test]
fn baseline_credits_distinct_files_and_rounds_tokens_before_flooring_savings() {
    let root = std::path::Path::new("/saved-baseline");
    let mut sources = MemorySource::default();
    let paths = ["a.rs", "missing.rs", "a.rs"].map(String::from);
    for (length, output, baseline, spent, saved, percent) in
        [(30, 10, 8, 3, 5, 62), (5, 6, 1, 2, 0, 0), (400, 100, 100, 25, 75, 75)]
    {
        let session = TestSavings::new(true);
        sources.insert(root.join("a.rs"), "é".repeat(length), 1);
        let result = count_tokens_saved(Some(&sources), root, &paths, &"x".repeat(output), "explore", Some(&session));
        assert_eq!(result.saved["files"], 1);
        assert_eq!(result.saved["baseline_tokens"], baseline);
        assert_eq!(result.saved["output_tokens"], spent);
        assert_eq!(result.saved["tokens_saved"], saved);
        assert_eq!(result.saved["percent"], percent);
        assert!(result.line.unwrap().contains(&format!("≈ {saved} tokens")));
    }
}
