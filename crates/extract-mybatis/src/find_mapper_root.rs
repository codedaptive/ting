//! `find_mapper_root`: the fork's `MyBatisExtractor.findMapperRoot`.

use std::sync::LazyLock;

use regex::bytes::Regex;

use ::source_files::js::index_of;
use ::source_files::js::js_regex;
use super::{quoted_attr, MapperRoot};

static MAPPER: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"<mapper\b([^>]*)>", ""));
/// `\b` keeps `<sqlMapConfig>` (the iBatis config root, which holds no statements) from matching.
static SQL_MAP: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"<sqlMap\b([^>]*)>", ""));

/// The mapper root of `units` (the comment-stripped source; `view` is its `js_view`), or None for XML that is not
/// a mapper. The first `<mapper …>` counts only with a `namespace`; otherwise the first `<sqlMap …>` counts, with
/// or without one. The body ends at the first matching closing tag after the opening one.
pub(crate) fn find_mapper_root(units: &[u16], view: &[u8]) -> Option<MapperRoot> {
    if let Some(caps) = MAPPER.as_ref().and_then(|re| re.captures(view)) {
        let (whole, attrs) = (caps.get(0)?, caps.get(1)?);
        if let Some(namespace) = quoted_attr(&units[attrs.range()], "namespace") {
            return Some(root(view, namespace, false, whole.end(), b"</mapper>"));
        }
    }
    let caps = SQL_MAP.as_ref()?.captures(view)?;
    let (whole, attrs) = (caps.get(0)?, caps.get(1)?);
    let namespace = quoted_attr(&units[attrs.range()], "namespace").unwrap_or_default();
    Some(root(view, namespace, true, whole.end(), b"</sqlMap>"))
}

fn root(view: &[u8], namespace: String, ibatis: bool, body_start: usize, close: &[u8]) -> MapperRoot {
    let body_end = index_of(view, close, body_start).unwrap_or(view.len());
    MapperRoot { namespace, ibatis, body_start, body_end }
}
