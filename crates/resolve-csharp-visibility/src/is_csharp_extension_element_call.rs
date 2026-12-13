//! `is_csharp_extension_element_call`: a C# extension method calling itself on a lambda's element.

use crate::is_csharp_extension_method::is_csharp_extension_method;
use resolve_name_memo::ExactNameMemo;
use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::context::{file_lines, ResolutionContext};
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

/// Fork `isCsharpExtensionElementCall` (name-matcher.ts:25813-25818): whether `method` is a C# extension method
/// (`is_csharp_extension_method`) whose text, from its first line up to the call's line and column, binds `receiver`
/// as a lambda parameter (`e =>`, `(e) =>`): serilog's `sequence.Elements.Select(e => e.LiteralValue())` inside
/// `LiteralValue(this LogEventPropertyValue @this)` walks a value's children, which is real recursion. The column
/// counts characters. The method's source is read through the resolver's `exact`.
pub fn is_csharp_extension_element_call(
    method: &Node,
    receiver: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    exact: &ExactNameMemo,
) -> bool {
    if !is_csharp_extension_method(method, ctx, exact) {
        return false;
    }
    let Some(lines) = file_lines(ctx, &r.file_path) else {
        return false;
    };
    let index = |line: u32| usize::try_from(line.saturating_sub(1)).unwrap_or(usize::MAX);
    let (start, call) = (index(method.start_line), index(r.line));
    let column = usize::try_from(r.column).unwrap_or(usize::MAX);
    let mut before: Vec<String> = lines.get(start..call.min(lines.len())).unwrap_or_default().to_vec();
    before.push(lines.get(call).map(|l| l.chars().take(column).collect()).unwrap_or_default());
    let lambda = format!(r"(?:^|[^A-Za-z0-9_.])\(?{}\)?\s*=>", regex::escape(receiver));
    cached_regex(&lambda).is_some_and(|p| p.is_match(&before.join("\n")))
}
