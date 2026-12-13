//! `is_scala_extension_method`: is a Scala function declared in an `extension (…)` block?

use std::sync::LazyLock;

use regex::Regex;

use resolve_base_model::context::file_lines;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

/// A line opening an `extension` block.
static EXTENSION: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^\s*extension(?-u:\b)").ok());

/// Whether `n` is declared in an `extension (…)` block (fork `isScalaExtensionMethod`, `name-matcher.ts:7783-7786`):
/// its own line or one of the three above it opens one.
pub(crate) fn is_scala_extension_method(n: &Node, ctx: &dyn ResolutionContext) -> bool {
    let Some(re) = EXTENSION.as_ref() else {
        return false;
    };
    let lines = file_lines(ctx, &n.file_path).unwrap_or_default();
    let from = n.start_line.saturating_sub(4) as usize;
    let to = n.start_line as usize;
    lines.iter().skip(from).take(to.saturating_sub(from)).any(|l| re.is_match(l))
}
