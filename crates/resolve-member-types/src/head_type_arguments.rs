//! `head_type_arguments`: the type arguments a class head gives one of its supertypes.

use crate::angle_arguments::angle_arguments;
use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::context::file_lines;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

/// The type arguments `cls`'s head (its first nine lines, up to the first `{`) gives the supertype `sup`, as simple
/// names (fork `headTypeArguments`): `DatabaseInitializer` for `: IntegrationTest<ParameterizedQueries.DatabaseInitializer>`.
/// Empty when the head names `sup` with no `<…>` after it.
pub(crate) fn head_type_arguments(
    cls: &Node,
    sup: &str,
    ctx: &dyn ResolutionContext,
) -> Vec<String> {
    let lines = file_lines(ctx, &cls.file_path).unwrap_or_default();
    let from = (cls.start_line.max(1) as usize - 1).min(lines.len());
    let to = (cls.start_line as usize + 8).min(lines.len());
    let joined = lines[from..to].join(" ");
    let head = joined.split('{').next().unwrap_or("");
    let pattern = format!(
        r"(?:[:,]|(?-u:\b)extends|(?-u:\b)implements)\s*(?:[A-Za-z0-9_.]+\.)?{}\s*<",
        regex::escape(sup)
    );
    let Some(at) = cached_regex(&pattern).and_then(|re| re.find(head)) else {
        return Vec::new();
    };
    angle_arguments(&head[at.start()..])
        .into_iter()
        .map(|a| {
            let bare = a.split('<').next().unwrap_or("");
            bare.rsplit('.').next().unwrap_or("").trim().to_string()
        })
        .collect()
}
