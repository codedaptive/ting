//! Spring MVC route nodes and their handler references (fork 4fdda779 src/resolution/frameworks/java.ts:236-320).

use crate::annotated_method_name::annotated_method_name;
use crate::join_path::join_path;
use crate::parse_mapping_paths::parse_mapping_paths;
use crate::read_annotation::read_annotation;
use crate::spring_node::spring_node;
use resolve_framework_syntax::line_at;
use resolve_framework_syntax::source_site;
use resolve_framework_syntax::utf16_width;
use resolve_framework_api::FrameworkExtractionResult;
use ::shared_model::{EdgeKind, Language, Node, NodeKind};
use regex::Regex;
use std::collections::HashMap;
use std::sync::LazyLock;

/// What may stand between a class-level `@RequestMapping(...)` and `class`: other annotations and class modifiers.
/// `\w` and `\b` are ASCII, as in the fork's JavaScript.
const TO_CLASS: &str = r"\s*(?:@[A-Za-z0-9_.]+(?:\([^)]*\))?\s*)*(?:public\s+|final\s+|abstract\s+|open\s+|data\s+|sealed\s+)*class(?-u:\b)";

fn compile(pattern: &str) -> Option<Regex> {
    Regex::new(pattern).ok()
}

// java.ts:240: the first `@RequestMapping(...)` written on a class is the path prefix.
static CLASS_MAPPING: LazyLock<Option<Regex>> =
    LazyLock::new(|| compile(&format!(r"@RequestMapping\s*\(([^)]*)\){TO_CLASS}")));
// java.ts:296: what follows a class-level `@RequestMapping`.
static ON_CLASS: LazyLock<Option<Regex>> = LazyLock::new(|| compile(&format!("^{TO_CLASS}")));
// java.ts:247.
static VERB_MAPPING: LazyLock<Option<Regex>> =
    LazyLock::new(|| compile(r"@(GetMapping|PostMapping|PutMapping|PatchMapping|DeleteMapping)(?-u:\b)"));
// java.ts:290.
static REQUEST_MAPPING: LazyLock<Option<Regex>> = LazyLock::new(|| compile(r"@RequestMapping(?-u:\b)"));
// java.ts:300.
static METHOD_ARG: LazyLock<Option<Regex>> =
    LazyLock::new(|| compile(r"method\s*=\s*[{\[]?\s*(?:RequestMethod\.)?([A-Za-z0-9_]+)"));

/// One file's routes so far, with what each new one needs: the file, its original and comment-blanked text, its
/// language, the class-level path prefixes and the time every node is stamped with.
struct Routes<'a> {
    file: &'a str,
    original: &'a str,
    safe: &'a str,
    lang: Language,
    prefixes: Vec<String>,
    updated_at: i64,
    result: FrameworkExtractionResult,
}

impl Routes<'_> {
    /// One route per prefix and path (prefix-major) for the mapping annotation at `start..end`, each with a
    /// reference to `handler` when there is one.
    fn push(&mut self, start: usize, end: usize, method: &str, paths: &[String], handler: Option<&str>) {
        let line = line_at(self.safe, start);
        // The width is measured on the original text: comment blanking keeps byte offsets, not UTF-16 widths.
        let width = utf16_width(self.original, start..end);
        for prefix in &self.prefixes {
            for path in paths.iter().map(|sub| join_path(prefix, sub)) {
                let node = Node {
                    id: format!("route:{}:{line}:{method}:{path}", self.file),
                    name: format!("{method} {path}"),
                    qualified_name: format!("{}::route:{path}", self.file),
                    end_column: width,
                    ..spring_node(self.file, line, self.lang, NodeKind::Route, self.updated_at)
                };
                if let Some(handler) = handler {
                    self.result.references.push(source_site(&node, handler.to_string(), EdgeKind::References));
                }
                self.result.nodes.push(node);
            }
        }
    }
}

/// The routes of one Java or Kotlin file: each `@GetMapping` .. `@DeleteMapping`, then each method-level
/// `@RequestMapping` (verb from its `method =`, else `ANY`), every path joined under every class-level prefix. A
/// verb mapping without a method under it is still a route, with no reference; a `@RequestMapping` needs one.
/// `safe` is `original` with comments blanked; `consts` maps the file's `static final String` names to values.
/// Every node is stamped with `updated_at`.
pub(crate) fn spring_route_nodes(
    file: &str,
    original: &str,
    safe: &str,
    lang: Language,
    consts: &HashMap<String, String>,
    updated_at: i64,
) -> FrameworkExtractionResult {
    let (Some(verb_mapping), Some(request_mapping)) = (VERB_MAPPING.as_ref(), REQUEST_MAPPING.as_ref()) else {
        return FrameworkExtractionResult::default();
    };
    let prefixes = CLASS_MAPPING
        .as_ref()
        .and_then(|re| re.captures(safe))
        .and_then(|caps| caps.get(1))
        .map_or_else(|| vec![String::new()], |args| parse_mapping_paths(args.as_str(), consts));
    let mut routes =
        Routes { file, original, safe, lang, prefixes, updated_at, result: FrameworkExtractionResult::default() };
    for caps in verb_mapping.captures_iter(safe) {
        let (Some(whole), Some(verb)) = (caps.get(0), caps.get(1)) else {
            continue;
        };
        let Some(annotation) = read_annotation(safe, whole.start(), lang) else {
            continue;
        };
        // java.ts:243-245: `GetMapping` is GET, .. `DeleteMapping` is DELETE.
        let method = verb.as_str().trim_end_matches("Mapping").to_ascii_uppercase();
        let paths = parse_mapping_paths(annotation.args, consts);
        let handler = annotated_method_name(safe, whole.start(), lang);
        routes.push(whole.start(), annotation.end, &method, &paths, handler.as_deref());
    }
    for found in request_mapping.find_iter(safe) {
        let Some(annotation) = read_annotation(safe, found.start(), lang) else {
            continue;
        };
        // A class-level mapping is the prefix, not a route.
        let after = ::shared_text::utf16_prefix(&safe[annotation.end..], 600);
        if ON_CLASS.as_ref().is_some_and(|re| re.is_match(after)) {
            continue;
        }
        let Some(handler) = annotated_method_name(safe, found.start(), lang) else {
            continue;
        };
        let method = METHOD_ARG
            .as_ref()
            .and_then(|re| re.captures(annotation.args))
            .and_then(|caps| caps.get(1))
            .map_or_else(|| "ANY".to_string(), |verb| verb.as_str().to_ascii_uppercase());
        let paths = parse_mapping_paths(annotation.args, consts);
        routes.push(found.start(), annotation.end, &method, &paths, Some(&handler));
    }
    routes.result
}
