//! What the Spring resolver extracts from one file (fork 4fdda779 src/resolution/frameworks/java.ts:214-330).

use crate::is_spring_config_file::is_spring_config_file;
use crate::spring_config_nodes::spring_config_nodes;
use crate::spring_route_nodes::spring_route_nodes;
use crate::spring_value_bindings::spring_value_bindings;
use resolve_framework_api::FrameworkExtractionResult;
use ::shared_model::Language;
use ::strip_comments::strip_comments::{strip_comments_for_regex, CommentLang};
use regex::Regex;
use std::collections::HashMap;
use std::sync::LazyLock;

// java.ts:232. `\b` and `\w` are ASCII, as in the fork's JavaScript.
static STRING_CONSTANT: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r#"(?-u:\b)static\s+final\s+String\s+([A-Za-z0-9_]+)\s*=\s*"([^"]*)"\s*;"#).ok()
});

/// A Spring config file's leaf keys; for a `.java` or `.kt` file, its routes with their handler references and then
/// its `@Value` / `@ConfigurationProperties` bindings, all read with comments blanked; nothing for any other file.
/// The file's `static final String` constants (the last of a name wins) stand in for mapping paths that name them.
/// Every node is stamped with `updated_at`.
pub(crate) fn extract_spring(file: &str, content: &str, updated_at: i64) -> FrameworkExtractionResult {
    if is_spring_config_file(file) {
        return spring_config_nodes(file, content, updated_at);
    }
    let lang = if file.ends_with(".kt") {
        Language::Kotlin
    } else if file.ends_with(".java") {
        Language::Java
    } else {
        return FrameworkExtractionResult::default();
    };
    let safe = strip_comments_for_regex(content, CommentLang::Java);
    let consts: HashMap<String, String> = STRING_CONSTANT.as_ref().map_or_else(HashMap::new, |re| {
        re.captures_iter(&safe)
            .filter_map(|caps| Some((caps.get(1)?.as_str().to_string(), caps.get(2)?.as_str().to_string())))
            .collect()
    });
    let mut result = spring_route_nodes(file, content, &safe, lang, &consts, updated_at);
    spring_value_bindings(file, content, &safe, lang, &mut result.nodes, &mut result.references, updated_at);
    result
}
