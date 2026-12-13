use tool_support_arguments::{error_result, format_refusal, tool_failure};
#[test]
fn refused_formats_name_bad_strings_and_handler_failures_give_retry_guidance() {
    for bad in [Some("table"), None] {
        let result = error_result(&format_refusal(bad));
        assert!(result.is_error);
        assert_eq!(result.content.len(), 1);
        let text = &result.content[0].text;
        assert!(text.starts_with("Error: ") && text.contains("text or json"));
        assert_eq!(text.contains("table"), bad.is_some());
    }
    let failure = tool_failure("reader closed");
    assert!(failure.is_error);
    for part in ["reader closed", "retry the call once", "continue without Ting"] {
        assert!(failure.content[0].text.contains(part));
    }
}
