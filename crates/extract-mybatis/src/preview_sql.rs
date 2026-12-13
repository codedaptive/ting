//! `preview_sql`: the fork's `MyBatisExtractor.previewSql`.

use std::sync::LazyLock;

use regex::bytes::Regex;

use ::source_files::js::js_regex;
use ::source_files::js::js_replace_all;
use ::source_files::js::js_trim_units;

static TAG: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"<[^>]+>", ""));
static SPACES: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"\s+", ""));

/// What a statement's docstring shows of its `body` (UTF-16 units): every tag a space, every run of JavaScript
/// whitespace one space, trimmed, then the first 200 UTF-16 units. A cut through a surrogate pair leaves a lone
/// surrogate in the fork's string; here it becomes U+FFFD, as a Rust string cannot hold one.
pub(crate) fn preview_sql(body: &[u16]) -> String {
    let space = |_: &[u16]| vec![u16::from(b' ')];
    let mut units = body.to_vec();
    for re in [&TAG, &SPACES] {
        if let Some(re) = re.as_ref() {
            units = js_replace_all(&units, re, space);
        }
    }
    let trimmed = js_trim_units(&units);
    String::from_utf16_lossy(&trimmed[..trimmed.len().min(200)])
}
