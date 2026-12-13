//! `binds_name_itself`: does a function body bind a name of its own?

use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::context::file_lines;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

/// Whether `func`'s body binds `name` itself (fork `bindsNameItself`): a `var`/`val`/`let`, an `out` variable, a
/// `foreach` or `for (… name :` loop variable, or a lambda parameter (`name =>`, `(a, name) =>`, `name ->`). Such a
/// binding shadows a field of that name, which the local inference that runs first cannot always type.
pub fn binds_name_itself(func: &Node, name: &str, ctx: &dyn ResolutionContext) -> bool {
    let lines = file_lines(ctx, &func.file_path).unwrap_or_default();
    let from = (func.start_line.max(1) as usize - 1).min(lines.len());
    let to = (func.end_line as usize).clamp(from, lines.len());
    let body = lines[from..to].join("\n");
    let r = regex::escape(name);
    let b = r"(?-u:\b)";
    let w = r"[A-Za-z0-9_]";
    let pattern = format!(
        r"{b}(?:var|val|let|out\s+[{w}.<>?]+|foreach\s*\(\s*[{w}.<>?,\s]+?)\s+{r}{b}|{b}for\s*\([^;)]*\s{r}\s*:|{b}{r}\s*=>|[(,]\s*{r}\s*(?:,[^()]*)?\)\s*=>|{b}{r}\s*(?:,[^{{}}]*)?->"
    );
    cached_regex(&pattern).is_some_and(|re| re.is_match(&body))
}
