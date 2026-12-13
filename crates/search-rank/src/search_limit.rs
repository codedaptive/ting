//! The caller's limit representation for `searchNodes` (queries.ts:1777-1778).

/// A Rust count or the fork's uncoerced JavaScript number.
#[derive(Clone, Copy)]
pub enum SearchLimit {
    Count(usize),
    Js(f64),
}

/// Accept integral values in [-2^63, 2^63); negative means unlimited. Others return `datatype mismatch`.
/// NaN binds as NULL. This range was probed with SQLite 3.54.1; the fork bundles Node v24.22.1.
pub(crate) fn sqlite_limit(value: f64) -> Result<usize, String> {
    // The upper endpoint is not an i64; the lower boundary may depend on the SQLite version.
    if !(-9_223_372_036_854_775_808.0..9_223_372_036_854_775_808.0).contains(&value)
        || value.fract() != 0.0
    {
        return Err("datatype mismatch".to_string());
    }
    Ok(if value < 0.0 {
        usize::MAX
    } else {
        value as usize
    })
}

/// Zero is empty; a finite positive integer sets the page size, saturating at `usize::MAX`.
/// Other numbers read all rows because the fork's page-length equality cannot match them.
pub(crate) fn filtered_page_limit(value: f64) -> usize {
    if value >= 0.0 && value.is_finite() && value.fract() == 0.0 {
        value as usize
    } else {
        usize::MAX
    }
}
