//! `php_model_factory_local_type`: the Eloquent model a PHP local holds from a static factory call.

use resolve_receiver_patterns::enclosing_scope_start_line;
use crate::php_ancestry::php_ancestry;
use crate::php_type_qn::php_type_qn;
use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::context::file_lines;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::{Language, NodeKind};

/// Eloquent's static methods that hand back a model of the class they are called on, as an assignment's value
/// (fork `ELOQUENT_FACTORY_CALL`, `name-matcher.ts:9433-9434`), `\w` read as ASCII as JavaScript does.
const ELOQUENT_FACTORY_CALL: &str = r"^\s*(?:(?:\$[A-Za-z0-9_]+\s*=\s*)*)(\\?[A-Z][A-Za-z0-9_\\]*)::(?:query\(\)\s*->\s*)?(?:create|forceCreate|firstOrCreate|firstOrNew|updateOrCreate|find|findOrFail)\s*\(";

/// The class name, as written, of the Eloquent model PHP local `$receiver` holds at `r` (fork
/// `phpModelFactoryLocalType`, `name-matcher.ts:9436-9460`). The nearest line at or above `r`, down to the start of
/// the function holding it (`enclosing_scope_start_line`), that begins with `$receiver` and assigns it (`=`, not `==`)
/// decides: its value must be a static factory call (`Post::query()->create(…)`, `Post::find(…)`) on a class the
/// project declares, under the name the file resolves it to, whose ancestry holds a qualified name ending `::Model`.
/// `None` for a receiver that is not a plain word, a file that cannot be read, or any other nearest assignment.
pub(crate) fn php_model_factory_local_type(
    receiver: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<String> {
    if receiver.is_empty() || !receiver.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
        return None;
    }
    let lines = file_lines(ctx, &r.file_path)?;
    let from = i64::from(enclosing_scope_start_line(r, ctx)) - 1;
    let variable = format!("${receiver}");
    let top = (i64::from(r.line) - 1).min(i64::try_from(lines.len()).ok()? - 1);
    for i in (from.max(0)..=top).rev() {
        let line = &lines[usize::try_from(i).ok()?];
        let Some(at) = line.find(&variable) else { continue };
        if !line[..at].trim().is_empty() {
            continue;
        }
        let Some(value) = assigned_value(&line[at + variable.len()..]) else { continue };
        let named = cached_regex(ELOQUENT_FACTORY_CALL)?.captures(value)?.get(1)?.as_str();
        return ctx
            .get_nodes_by_qualified_name(&php_type_qn(named, &r.file_path, ctx))
            .iter()
            .filter(|n| n.language == Language::Php && n.kind == NodeKind::Class)
            .any(|d| {
                php_ancestry(std::slice::from_ref(&d.qualified_name), ctx).qns.iter().any(|qn| qn.ends_with("::Model"))
            })
            .then(|| named.to_string());
    }
    None
}

/// What follows `= ` in `rest` (fork `/^\s*=(?!=)\s*(.*)$/`): `None` for `==`, no `=`, or a value holding a line
/// terminator JavaScript's `.` does not match.
fn assigned_value(rest: &str) -> Option<&str> {
    let after = &rest[cached_regex(r"^\s*=")?.find(rest)?.end()..];
    if after.starts_with('=') {
        return None;
    }
    let value = cached_regex(r"^\s*([^\n\r\u{2028}\u{2029}]*)$")?.captures(after)?.get(1)?;
    Some(&after[value.start()..value.end()])
}
