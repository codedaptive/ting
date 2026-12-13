//! A SvelteKit file path as its URL route (fork 4fdda779 src/resolution/frameworks/svelte.ts:266-296):
//! `src/routes/blog/[slug]/+page.svelte` is `/blog/:slug`.

use regex::Regex;
use std::sync::LazyLock;

/// svelte.ts:289-291, applied in the fork's order: rest, optional, then plain parameters; a `=matcher` is dropped.
static PARAMETERS: LazyLock<Result<[(Regex, &'static str); 3], regex::Error>> = LazyLock::new(|| {
    Ok([
        (Regex::new(r"\[\.\.\.([^\]=]+)(?:=[^\]]*)?\]")?, "*${1}"),
        (Regex::new(r"\[{2}([^\]=]+)(?:=[^\]]*)?\]{2}")?, ":${1}?"),
        (Regex::new(r"\[([^\]=]+)(?:=[^\]]*)?\]")?, ":${1}"),
    ])
});

/// svelte.ts:287: a `(group)` directory shares a layout and never appears in the URL.
static GROUP: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| Regex::new(r"^\(.*\)$"));

const ROUTES: &str = "/routes/";

pub(crate) fn svelte_route_path(file_path: &str) -> Option<String> {
    let normalized = file_path.replace('\\', "/");
    let after_routes = &normalized[normalized.find(ROUTES)? + ROUTES.len()..];
    let dir = after_routes.rfind('/').map_or("", |slash| &after_routes[..slash]);
    let group = GROUP.as_ref().ok()?;
    let joined = dir
        .split('/')
        .filter(|segment| !segment.is_empty() && !group.is_match(segment))
        .collect::<Vec<_>>()
        .join("/");
    let replaced = PARAMETERS.as_ref().ok()?.iter().fold(joined, |route, (pattern, replacement)| {
        pattern.replace_all(&route, *replacement).into_owned()
    });
    if replaced.is_empty() {
        return Some("/".to_string());
    }
    // svelte.ts:293-295: one trailing slash is trimmed.
    Some(format!("/{}", replaced.strip_suffix('/').unwrap_or(&replaced)))
}
