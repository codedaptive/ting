//! `parse_vue_routes`: every route a file's routes tables declare (fork frameworks/vue-router.ts:94-196).

use crate::route_walk::RouteWalk;
use crate::vue_route_entry::VueRouteEntry;
use resolve_framework_object_literal::{match_bracket, top_level_objects};
use ::strip_comments::strip_comments::{strip_comments_for_regex, CommentLang};
use regex::Regex;
use std::collections::HashSet;
use std::sync::LazyLock;

/// :95: a file that builds a router.
static ROUTER_FACTORY: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| {
    Regex::new(r"\b(?:createRouter|createWebHistory|createWebHashHistory|createMemoryHistory)\s*\(|\bnew\s+(?:VueRouter|Router)\s*\(")
});

/// :98: a `routes: [` or `routes = [` array.
static ROUTES_ARRAY: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| Regex::new(r"\broutes\s*[:=]\s*\["));

/// :101: an import from `vue-router`.
static VUE_ROUTER_IMPORT: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r#"\bfrom\s*['"]vue-router['"]"#));

/// :104: a file in a `router/` or `routes/` directory, or named `router.js` / `routes.ts` and the like.
static ROUTE_FILE_PATH: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"(?:^|/)(?:router|routes)(?:/|\.[cm]?[jt]s$)"));

/// :111: where a table opens, its last character the `[` or `{`: a `routes: [` field, or a declaration named for
/// routes or routers (`const constantRoutes = [`, `const routes: RouteRecordRaw[] = [`, `const tableRouter = {`).
static TABLE_OPENERS: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| {
    Regex::new(r"\broutes\s*[:=]\s*\[|\b(?:const|let|var)\s+(?:[A-Za-z_$][0-9A-Za-z_$]*)?(?:[Rr]outes?|[Rr]outers?)\s*(?::[^=;\n]*)?=\s*[\[{]")
});

/// The routes of `content`, read only from a file that builds a router, holds a `routes` array, imports
/// `vue-router` or sits under a `router/` or `routes/` path. Those gates read the raw text; the tables are read from
/// the text with its comments blanked. Each table found is walked
/// object by object (an object opener is one route, an array opener a list of them); the walk resumes after the
/// table it read. Children come before the route that holds them.
pub(crate) fn parse_vue_routes(content: &str, file_path: &str) -> Vec<VueRouteEntry> {
    let matches = |re: &LazyLock<Result<Regex, regex::Error>>, text: &str| re.as_ref().is_ok_and(|re| re.is_match(text));
    let route_file = matches(&ROUTER_FACTORY, content)
        || matches(&ROUTES_ARRAY, content)
        || matches(&VUE_ROUTER_IMPORT, content)
        || matches(&ROUTE_FILE_PATH, file_path);
    let Some(openers) = TABLE_OPENERS.as_ref().ok().filter(|_| route_file) else {
        return Vec::new();
    };
    let safe = strip_comments_for_regex(content, CommentLang::TypeScript);
    let mut walk = RouteWalk { safe: &safe, out: Vec::new(), seen: HashSet::new() };
    let mut from = 0;
    while let Some(opener) = openers.find_at(&safe, from) {
        from = opener.end();
        let open = opener.end() - 1;
        let Some(close) = match_bracket(&safe, open) else {
            continue;
        };
        if safe.as_bytes()[open] == b'{' {
            walk.visit(open..close, None, &[], 0);
        } else {
            for obj in top_level_objects(&safe, open + 1, close) {
                walk.visit(obj, None, &[], 0);
            }
        }
        from = close;
    }
    walk.out
}
