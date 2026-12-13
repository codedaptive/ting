//! `scala_anonymous_bases`: the types an anonymous class around a Scala site instantiates.

use std::sync::LazyLock;

use regex::Regex;

use resolve_base_model::context::file_lines;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;

/// How many lines are read, the site's own included (fork `name-matcher.ts:7739`).
const LOOKBACK_LINES: usize = 400;

/// `new A[T](args) with B[U]` written just before an opening brace.
static NEW_HEAD: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(
        r"(?-u:\b)new\s+([0-9A-Za-z_.]+(?:\s*\[[^\]]*\])?(?:\s*\([^)]*\))?(?:\s+with\s+[0-9A-Za-z_.]+(?:\s*\[[^\]]*\])?)*)\s*$",
    )
    .ok()
});
/// Type and value arguments, dropped from the head.
static ARGS: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"\[[^\]]*\]|\([^)]*\)").ok());
/// The `with` between mixins.
static WITH: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"\s+with\s+").ok());

/// The simple names of the types each anonymous class around `r` instantiates (fork `scalaAnonymousBases`,
/// `name-matcher.ts:7735-7751`): `new scopt.OptionParser[Config]("scopt") { head("scopt") }` puts OptionParser's
/// members in scope. Read backwards from the end of the site's line over it and the 399 lines above it, skipping
/// braces already closed.
pub(crate) fn scala_anonymous_bases(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Vec<String> {
    let (Some(new_head), Some(args), Some(with)) = (NEW_HEAD.as_ref(), ARGS.as_ref(), WITH.as_ref()) else {
        return Vec::new();
    };
    let lines = file_lines(ctx, &r.file_path).unwrap_or_default();
    let last = r.line as usize;
    let mut bases = Vec::new();
    let mut depth = 0u32;
    for text in (last.saturating_sub(LOOKBACK_LINES)..last).rev().filter_map(|i| lines.get(i)) {
        for (at, ch) in text.char_indices().rev() {
            if ch == '}' {
                depth += 1;
            } else if ch == '{' {
                if depth > 0 {
                    depth -= 1;
                    continue;
                }
                let Some(head) = new_head.captures(&text[..at]).and_then(|c| c.get(1)) else {
                    continue;
                };
                let head = args.replace_all(head.as_str(), "");
                for base in with.split(&head) {
                    let base = base.trim();
                    bases.push(base.rsplit('.').next().unwrap_or(base).to_owned());
                }
            }
        }
    }
    bases
}
