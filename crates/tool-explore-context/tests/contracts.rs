#[path = "cases/build_call_paths_section.rs"]
mod build_call_paths_section;
#[path = "cases/build_low_confidence_note.rs"]
mod build_low_confidence_note;
#[path = "cases/build_task_context.rs"]
mod build_task_context;
#[path = "cases/expand_context_tests.rs"]
mod expand_context_tests;
#[path = "cases/format_context_as_json.rs"]
mod format_context_as_json;
#[path = "cases/format_context_as_markdown.rs"]
mod format_context_as_markdown;

#[test]
fn byte_units_switch_at_binary_thresholds() {
    use tool_explore_context::format_bytes;
    for (bytes, expected) in [
        (0, "0 bytes"), (1023, "1023 bytes"), (1024, "1.0 KB"),
        (1536, "1.5 KB"), (1048575, "1024.0 KB"), (1048576, "1.0 MB"),
    ] {
        assert_eq!(format_bytes(bytes), expected);
    }
}

#[test]
fn context_defaults_limit_code_blocks_and_source_size() {
    let options = tool_explore_context::BuildContextOptions::default();
    assert!(options.include_code);
    assert_eq!((options.max_code_blocks, options.max_code_block_size), (5, 1500));
}
