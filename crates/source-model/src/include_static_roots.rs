//! `include_static_roots`: the folders an `include` pattern list needs walked.

/// Glob metacharacters that end a pattern's literal prefix.
const GLOB_META: [char; 7] = ['*', '?', '[', ']', '{', '}', '!'];

/// The fork's `includeStaticRoots`: each pattern's literal leading folders, trailing-slashed (`Tools/**` and `Tools/`
/// give `Tools/`; `src/local/file.ts`, a wholly literal file pattern, gives its folder `src/local/`). A pattern that
/// starts with a glob gives `""`, a whole-tree walk, and nothing narrower then matters. Roots nested under a broader
/// one are dropped, so each subtree is walked once.
pub fn include_static_roots(patterns: &[String]) -> Vec<String> {
    let mut roots: Vec<String> = Vec::new();
    for pattern in patterns {
        let mut text = pattern.trim_start_matches('/');
        let trailing_slash = text.ends_with('/');
        if trailing_slash {
            text = &text[..text.len() - 1];
        }
        let segments: Vec<&str> = text.split('/').filter(|segment| !segment.is_empty()).collect();
        let mut lead: Vec<&str> = segments
            .iter()
            .copied()
            .take_while(|segment| !segment.contains(GLOB_META))
            .collect();
        let had_wildcard = lead.len() < segments.len();
        if !had_wildcard && !trailing_slash {
            lead.pop();
        }
        if lead.is_empty() {
            return vec![String::new()];
        }
        let root = format!("{}/", lead.join("/"));
        if !roots.contains(&root) {
            roots.push(root);
        }
    }
    roots
        .iter()
        .filter(|r| !roots.iter().any(|other| other != *r && r.starts_with(other.as_str())))
        .cloned()
        .collect()
}
