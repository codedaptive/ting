//! `@Value("${key}")` and `@ConfigurationProperties(prefix = "...")` bindings in Java and Kotlin source (fork 4fdda779
//! src/resolution/frameworks/java.ts:447-522).

use crate::spring_node::spring_node;
use resolve_framework_syntax::line_at;
use resolve_framework_syntax::source_site;
use resolve_framework_syntax::utf16_width;
use shared_text::is_js_whitespace as is_js_space;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::{EdgeKind, Language, Node, NodeKind};
use regex::Regex;
use std::sync::LazyLock;

// java.ts:458: the key before any `:default`.
static VALUE: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r#"@Value\s*\(\s*["']\$\{([^}:]+)(?::[^}]*)?\}["']\s*\)"#).ok()
});

// java.ts:490.
static CONFIGURATION_PROPERTIES: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r#"@ConfigurationProperties\s*\(\s*(?:prefix\s*=\s*)?["']([^"']+)["']"#).ok()
});

/// One `Constant` node and one `References` reference from it per binding in `safe` (comments blanked), appended
/// to `nodes` and `refs`: every `@Value` first, then every `@ConfigurationProperties`. A `@Value` node is
/// `spring-value:{file}:{line}:{key}`, signature `@Value("{key}")`, referencing `key`. A `@ConfigurationProperties`
/// node is `spring-cp:{file}:{line}:{prefix}`, signature `@ConfigurationProperties("{prefix}")`, referencing
/// `{prefix}:prefix`, the sentinel that tells `resolve_spring` to bind the whole subtree. Each node spans the whole
/// match in UTF-16 units of `original`, the fork's width: blanking keeps byte offsets, so the match's range is the
/// same in both texts, but a blanked non-ASCII comment character counts one space per byte in `safe`. Every node is
/// stamped with `updated_at`.
pub(crate) fn spring_value_bindings(
    file: &str,
    original: &str,
    safe: &str,
    lang: Language,
    nodes: &mut Vec<Node>,
    refs: &mut Vec<UnresolvedRef>,
    updated_at: i64,
) {
    let kinds = [
        (&VALUE, "spring-value", "@Value", ""),
        (&CONFIGURATION_PROPERTIES, "spring-cp", "@ConfigurationProperties", ":prefix"),
    ];
    for (pattern, id_kind, annotation, sentinel) in kinds {
        let Some(pattern) = pattern.as_ref() else {
            continue;
        };
        for caps in pattern.captures_iter(safe) {
            let (Some(whole), Some(key)) = (caps.get(0), caps.get(1)) else {
                continue;
            };
            let key = key.as_str().trim_matches(is_js_space);
            if key.is_empty() {
                continue;
            }
            let line = line_at(safe, whole.start());
            let node = Node {
                id: format!("{id_kind}:{file}:{line}:{key}"),
                name: key.to_string(),
                qualified_name: format!("{file}::{annotation}:{key}"),
                end_column: utf16_width(original, whole.range()),
                signature: Some(format!("{annotation}(\"{key}\")")),
                ..spring_node(file, line, lang, NodeKind::Constant, updated_at)
            };
            refs.push(source_site(&node, format!("{key}{sentinel}"), EdgeKind::References));
            nodes.push(node);
        }
    }
}
