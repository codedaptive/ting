//! A path under `src/pages/` as an Astro route path (fork 4fdda779 src/resolution/frameworks/astro.ts:197-220):
//! `blog/[slug].astro` -> `/blog/:slug`, `blog/[...path].astro` -> `/blog/*path`, `api/posts.ts` -> `/api/posts`,
//! `index.astro` -> `/`.

use regex::Regex;
use std::sync::LazyLock;

// Each pattern is a literal that compiles; a `None` (it did not) leaves the text as the fork's no-match would.
static EXTENSION: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"\.(astro|ts|js|mjs)$").ok());
static INDEX: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"(^|/)index$").ok());
static REST_PARAM: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"\[\.\.\.([^\]]+)\]").ok());
static PARAM: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"\[([^\]]+)\]").ok());

pub(crate) fn astro_route_path(after_pages: &str) -> String {
    let without_ext = replace(&EXTENSION, after_pages, "", false);
    // An index file maps to its parent path (index -> /, blog/index -> /blog).
    let without_index = replace(&INDEX, &without_ext, "$1", false);
    let without_index = without_index.strip_suffix('/').unwrap_or(&without_index);
    let rest = replace(&REST_PARAM, without_index, "*$1", true);
    let mut route = format!("/{}", replace(&PARAM, &rest, ":$1", true));
    if route != "/" && route.ends_with('/') {
        route.pop();
    }
    route
}

/// `text` with the first match of `pattern` (every match when `all`, the fork's `/g`) replaced by `with`.
fn replace(pattern: &Option<Regex>, text: &str, with: &str, all: bool) -> String {
    match pattern {
        Some(re) if all => re.replace_all(text, with).into_owned(),
        Some(re) => re.replace(text, with).into_owned(),
        None => text.to_string(),
    }
}
