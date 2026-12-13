//! The bases a Python class's own `class` line names.

use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

use crate::python_lines::python_lines;
use resolve_python_text::PYTHON_DOTTED_NAME;

/// The bases `cls`'s own `class` line names, as written (`Base`, `models.Model`) (fork `pythonClassBaseNames`,
/// name-matcher.ts:28446-28455). The header is the class's first five lines (`python_lines`) joined by spaces; the
/// list is the first parenthesised text after `class <name>`, split on `,` and trimmed. Only dotted names count, so
/// a generic (`Generic[T]`) or `metaclass=...` is dropped, and so is `object`. An unreadable file names none.
pub fn python_class_base_names(cls: &Node, ctx: &dyn ResolutionContext) -> Vec<String> {
    let Some(lines) = python_lines(ctx, &cls.file_path) else {
        return Vec::new();
    };
    let start = (cls.start_line as usize).saturating_sub(1).min(lines.len());
    let end = (cls.start_line as usize + 4).min(lines.len()).max(start);
    let header = lines[start..end].join(" ");
    let pattern = format!(r"(?-u:\b)class\s+{}\s*\(([^)]*)\)", ::regex::escape(&cls.name));
    let bases = cached_regex(&pattern)
        .and_then(|re| re.captures(&header).and_then(|c| c.get(1)).map(|m| m.as_str().to_string()))
        .unwrap_or_default();
    bases
        .split(',')
        .map(str::trim)
        .filter(|b| *b != "object" && PYTHON_DOTTED_NAME.as_ref().is_some_and(|re| re.is_match(b)))
        .map(String::from)
        .collect()
}
