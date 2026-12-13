//! `strip_prefix`: the path of a `+++` patch header as `--name-status -z` prints it (fork diff.ts:399-410).

use crate::unquote_c::unquote_c;

/// `b/src/x.ts` becomes `src/x.ts`. A C-quoted header (`"b/src/a\"b.ts"`) is decoded first, and kept as it is when
/// it does not decode. An unquoted one loses what follows a tab: git appends a tab to a name containing a space,
/// and a tab inside a name forces quoting, so it cannot be part of an unquoted one. The patch pass forces
/// `--dst-prefix=b/`, so `b/` is the only prefix removed.
pub(crate) fn strip_prefix(raw: &str) -> String {
    let name = if raw.starts_with('"') {
        unquote_c(raw).unwrap_or_else(|| raw.to_owned())
    } else {
        raw.split_once('\t').map_or(raw, |(head, _)| head).to_owned()
    };
    match name.strip_prefix("b/") {
        Some(rest) => rest.to_owned(),
        None => name,
    }
}
