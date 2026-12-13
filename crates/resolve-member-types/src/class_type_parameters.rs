//! `class_type_parameters`: the type parameters a class declares in its head.

use std::sync::OnceLock;

use regex::Regex;

use crate::angle_arguments::angle_arguments;
use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::context::file_lines;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

fn parameter_name() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"([A-Za-z_][A-Za-z0-9_]*)\s*(?:extends(?-u:\b).*|:.*)?$").expect("valid regex")
    })
}

fn variance() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^(?:in|out|reified)\s+").expect("valid regex"))
}

/// The type parameters `decl` declares after its name in its first four lines (fork `declaredTypeParameters`):
/// `TFixture` for `class IntegrationTest<TFixture>`, `T` for `<out T : Bound>` or `<T extends Bound>`; an entry that
/// names no parameter is `""`, so positions still line up with the type arguments a subclass gives. Empty when the
/// name has no `<…>` after it.
pub fn class_type_parameters(decl: &Node, ctx: &dyn ResolutionContext) -> Vec<String> {
    let lines = file_lines(ctx, &decl.file_path).unwrap_or_default();
    let from = (decl.start_line.max(1) as usize - 1).min(lines.len());
    let to = (decl.start_line as usize + 3).min(lines.len());
    let head = lines[from..to].join(" ");
    let pattern = format!(r"(?-u:\b){}\s*<", regex::escape(&decl.name));
    let Some(at) = cached_regex(&pattern).and_then(|re| re.find(&head)) else {
        return Vec::new();
    };
    angle_arguments(&head[at.start()..])
        .iter()
        .map(|p| {
            let p = variance().replace(p, "");
            parameter_name()
                .captures(&p)
                .map_or_else(String::new, |c| c[1].to_string())
        })
        .collect()
}
