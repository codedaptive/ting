//! `is_cpp_deleted_function`: whether a C or C++ function is declared `= delete`.

use crate::cpp_macro_method_head::cpp_macro_method_head;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;
use regex::Regex;
use std::sync::LazyLock;

/// How many lines from the function's first line on its declaration is read over (fork `startLine + 11`).
const LINES_READ: usize = 12;

/// `= delete` as a word (fork `/=\s*delete\b/`).
static DELETED: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"=\s*delete(?-u:\b)").ok());

/// Whether the C or C++ function or method `n`, named `name`, is declared deleted: over its first twelve lines, from
/// the first `name(` on to the declaration's `;` or body, it says `= delete` (protobuf's
/// `void reset(T* PROTOBUF_NULLABLE) = delete;`). A method a macro defines has a body, so it never is; nor is one whose
/// file cannot be read or whose name is not followed by `(` there (fork `isCppDeletedFunction`,
/// name-matcher.ts:19462-19482).
pub(crate) fn is_cpp_deleted_function(n: &Node, name: &str, ctx: &dyn ResolutionContext) -> bool {
    if cpp_macro_method_head(n).is_some() {
        return false;
    }
    let Some(lines) = ctx.read_lines(&n.file_path) else {
        return false;
    };
    let first = (n.start_line as usize).saturating_sub(1).min(lines.len());
    let text = lines[first..(first + LINES_READ).min(lines.len())].join("\n");
    let Ok(named) = Regex::new(&format!(r"(?-u:\b){}\s*\(", regex::escape(name))) else {
        return false;
    };
    let Some(at) = named.find(&text) else {
        return false;
    };
    let declaration = text[at.start()..].split([';', '{']).next().unwrap_or_default();
    DELETED.as_ref().is_some_and(|deleted| deleted.is_match(declaration))
}
