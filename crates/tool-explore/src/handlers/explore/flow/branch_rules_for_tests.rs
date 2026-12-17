// codechi:test rit
use super::*;
#[test]
fn supported_rules_use_language_boundaries_and_unknown_languages_do_not_guess() {
    assert!(branch_rules_for("rust").is_none());
    assert!(branch_rules_for("python")
        .unwrap()
        .boundaries
        .contains(&"function_definition"));
    for lang in [
        "typescript",
        "tsx",
        "javascript",
        "jsx",
        "swift",
        "python",
        "java",
        "kotlin",
        "csharp",
        "go",
        "c",
        "cpp",
        "objc",
    ] {
        assert!(branch_rules_for(lang).is_some(), "{lang}");
    }
}
