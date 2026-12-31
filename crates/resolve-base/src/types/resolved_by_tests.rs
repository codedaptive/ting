// codechi:test zut
//! `ResolvedBy` text forms are the fork's `resolvedBy` strings.

use super::ResolvedBy;

#[test]
fn every_strategy_has_the_forks_text() {
    let all = [
        (ResolvedBy::ExactMatch, "exact-match"),
        (ResolvedBy::Import, "import"),
        (ResolvedBy::QualifiedName, "qualified-name"),
        (ResolvedBy::Framework, "framework"),
        (ResolvedBy::Fuzzy, "fuzzy"),
        (ResolvedBy::InstanceMethod, "instance-method"),
        (ResolvedBy::FilePath, "file-path"),
        (ResolvedBy::FunctionRef, "function-ref"),
    ];
    for (by, text) in all {
        assert_eq!(by.as_str(), text);
    }
}
