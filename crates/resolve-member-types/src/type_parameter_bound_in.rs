//! `type_parameter_bound_in`: what a type parameter of some declarations is bounded by.

use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::context::file_lines;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

/// What `type_name` stands for as a type parameter of one of `decls`, read from each head (its first six lines, up to
/// `{`; fork `typeParameterBoundIn`): `Some(Some(bound))` for `<T extends Bound>`, `<T : Bound>`, `<T: Bound>` or
/// `where T : Bound` (the bound's last segment), `Some(None)` for a parameter with no named bound, `None` when it is
/// no type parameter there (or not a capitalized name).
pub(crate) fn type_parameter_bound_in(
    type_name: &str,
    decls: &[Node],
    ctx: &dyn ResolutionContext,
) -> Option<Option<String>> {
    let named = type_name.starts_with(|c: char| c.is_ascii_uppercase())
        && type_name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_');
    if !named {
        return None;
    }
    let t = type_name;
    let opener = r"[<,]\s*(?:in\s+|out\s+|reified\s+)?";
    let bounded = cached_regex(&format!(
        r"{opener}{t}\s*(?:extends|:)\s*([A-Z][A-Za-z0-9_.]*)"
    ))?;
    let in_where = cached_regex(&format!(r"(?-u:\b)where\s+{t}\s*:\s*([A-Z][A-Za-z0-9_.]*)"))?;
    let listed = cached_regex(&format!(r"{opener}{t}\s*[,>]"))?;
    let mut declared = false;
    for n in decls {
        let lines = file_lines(ctx, &n.file_path).unwrap_or_default();
        let from = (n.start_line.max(1) as usize - 1).min(lines.len());
        let to = (n.start_line as usize + 5).min(lines.len());
        let joined = lines[from..to].join(" ");
        let head = joined.split('{').next().unwrap_or("");
        let bound = bounded.captures(head).or_else(|| in_where.captures(head));
        if let Some(b) = bound {
            return Some(Some(b[1].rsplit('.').next().unwrap_or("").to_string()));
        }
        declared |= listed.is_match(head);
    }
    declared.then_some(None)
}
