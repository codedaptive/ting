use std::sync::LazyLock;

use ::regex::Regex;
use ::resolve_base::cached_regex::cached_regex;
use ::resolve_base::context::{file_lines, ResolutionContext};
use ::shared::Node;

static RETURNED: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"(?m)^\s*(?:return|yield)\s+([A-Za-z_][A-Za-z0-9_.]*)\s*(\()?").ok()
});

pub(crate) fn fixture_returned_class(fixture: &Node, ctx: &dyn ResolutionContext) -> Option<String> {
    let lines = file_lines(ctx, &fixture.file_path).unwrap_or_default();
    let to = (fixture.end_line as usize).min(lines.len());
    let body = lines[(fixture.start_line as usize).min(to)..to].join("\n");
    let returned = RETURNED.as_ref()?.captures(&body)?;
    let class = if returned.get(2).is_some() {
        returned[1].to_string()
    } else {
        let local = cached_regex(&format!(
            r"(?m)^\s*{}\s*=\s*([A-Za-z_][A-Za-z0-9_.]*)\s*\(",
            ::regex::escape(&returned[1])
        ))?;
        local.captures(&body)?[1].to_string()
    };
    let last = class.rsplit('.').next()?;
    last.starts_with(|c: char| c.is_ascii_uppercase())
        .then(|| last.to_string())
}
