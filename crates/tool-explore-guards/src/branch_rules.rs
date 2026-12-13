//! Scope and block node kinds for the languages supported by the pinned branch-guard walk.
pub struct BranchRules {
    pub boundaries: &'static [&'static str],
    pub inline: &'static [&'static str],
    pub bindings: &'static [&'static str],
    pub blocks: &'static [&'static str],
}

/// Unsupported languages have no guards.
pub fn branch_rules_for(language: &str) -> Option<BranchRules> {
    match language {
        "typescript" | "tsx" | "javascript" | "jsx" | "swift" | "python" | "java" => {
            crate::branch_rules_web(language)
        }
        "kotlin" | "csharp" | "go" | "c" | "cpp" | "objc" => crate::branch_rules_native(language),
        _ => None,
    }
}
