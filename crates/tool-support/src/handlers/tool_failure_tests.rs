// codechi:test zut
use super::tool_failure::tool_failure;

#[test]
fn names_the_failure_in_the_forks_words() {
    let result = tool_failure("index database: disk I/O error");
    assert!(result.is_error);
    assert_eq!(
        result.content[0].text,
        "Error: Tool execution failed: index database: disk I/O error. This is an internal Ting error — \
         retry the call once; if it persists, continue without Ting for this task."
    );
}
