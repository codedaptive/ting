//! One constant node per leaf key of a Spring `.properties` or YAML config file (fork 4fdda779
//! src/resolution/frameworks/java.ts:342-445).

use crate::spring_node::spring_node;
use resolve_framework_syntax::utf16_width;
use resolve_framework_api::FrameworkExtractionResult;
use shared_text::is_js_whitespace as is_js_space;
use ::shared_model::{Language, Node, NodeKind};

/// A leaf: its dotted key, 1-based line and value text (measured for the node's width, never stored).
type Leaf<'a> = (String, u32, &'a str);

/// The file's lines split at `\n` or `\r\n`, as the fork's `split(/\r?\n/)`.
fn lines(content: &str) -> impl Iterator<Item = (u32, &str)> {
    content.split('\n').zip(1u32..).map(|(raw, line)| (line, raw.strip_suffix('\r').unwrap_or(raw)))
}

/// `k1.k2 = value` or `k1.k2: value` lines (java.ts:382-405). `#` and `!` lines are comments; a backslash escapes
/// the next character, so `a\=b=c` has the key `a\=b`. A line without a separator is skipped; continuation lines
/// are not joined.
fn properties_leaves(content: &str) -> Vec<Leaf<'_>> {
    lines(content)
        .filter_map(|(line, raw)| {
            let trimmed = raw.trim_matches(is_js_space);
            if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with('!') {
                return None;
            }
            let bytes = raw.as_bytes();
            let mut j = 0;
            let sep = loop {
                match bytes.get(j)? {
                    b'=' | b':' => break j,
                    b'\\' if j + 1 < bytes.len() => j += 2,
                    _ => j += 1,
                }
            };
            let key = raw[..sep].trim_matches(is_js_space).to_string();
            Some((key, line, raw[sep + 1..].trim_matches(is_js_space)))
        })
        .collect()
}

/// The byte offset of the first `:` outside a quoted string, or `None`.
fn yaml_colon(raw: &str) -> Option<usize> {
    let bytes = raw.as_bytes();
    let mut quote: Option<u8> = None;
    for (j, &c) in bytes.iter().enumerate() {
        if let Some(q) = quote {
            if c == q && (j == 0 || bytes[j - 1] != b'\\') {
                quote = None;
            }
        } else if c == b'"' || c == b'\'' {
            quote = Some(c);
        } else if c == b':' {
            return Some(j);
        }
    }
    None
}

/// YAML leaves by indentation (java.ts:408-443): a stack of `(indent, key)` builds each dotted path, and a leaf is
/// a key with a value on its own line. List items, `---` separators and comments are skipped; a flow mapping
/// (`{ a: 1 }`) is one leaf. One leading and one trailing quote come off the value.
fn yaml_leaves(content: &str) -> Vec<Leaf<'_>> {
    let mut stack: Vec<(usize, String)> = Vec::new();
    let mut leaves = Vec::new();
    for (line, raw) in lines(content) {
        let trimmed = raw.trim_matches(is_js_space);
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed == "---" || trimmed.starts_with("- ") {
            continue;
        }
        let indent = raw.bytes().take_while(|b| *b == b' ' || *b == b'\t').count();
        let Some(colon) = yaml_colon(raw) else {
            continue;
        };
        let key = raw[indent..colon].trim_matches(is_js_space);
        if key.is_empty() {
            continue;
        }
        let after = raw[colon + 1..].trim_matches(is_js_space);
        while stack.last().is_some_and(|(top, _)| *top >= indent) {
            stack.pop();
        }
        let dotted =
            stack.iter().map(|(_, k)| k.as_str()).chain([key]).collect::<Vec<_>>().join(".");
        if after.is_empty() || after.starts_with('#') {
            stack.push((indent, key.to_string()));
        } else {
            let value = after.strip_prefix(['"', '\'']).unwrap_or(after);
            leaves.push((dotted, line, value.strip_suffix(['"', '\'']).unwrap_or(value)));
        }
    }
    leaves
}

/// The leaf keys of `file` as `Constant` nodes: id `spring-config:{file}:{line}:{key}`, name the key's last part,
/// qualified name and signature the dotted key, language `Properties` for a `.properties` file (any case) and `Yaml`
/// otherwise, end column the value's UTF-16 length. The value itself is never stored (#383): config files hold
/// secrets, and a docstring would put them in agents' context. No references. Every node is stamped with
/// `updated_at`.
pub(crate) fn spring_config_nodes(file: &str, content: &str, updated_at: i64) -> FrameworkExtractionResult {
    let properties = file.to_ascii_lowercase().ends_with(".properties");
    let (language, leaves) = if properties {
        (Language::Properties, properties_leaves(content))
    } else {
        (Language::Yaml, yaml_leaves(content))
    };
    let nodes = leaves
        .into_iter()
        .filter(|(key, _, _)| !key.is_empty())
        .map(|(key, line, value)| Node {
            id: format!("spring-config:{file}:{line}:{key}"),
            name: key.rsplit('.').next().unwrap_or(&key).to_string(),
            signature: Some(key.clone()),
            end_column: utf16_width(value, 0..value.len()),
            qualified_name: key,
            ..spring_node(file, line, language, NodeKind::Constant, updated_at)
        })
        .collect();
    FrameworkExtractionResult { nodes, ..FrameworkExtractionResult::default() }
}
