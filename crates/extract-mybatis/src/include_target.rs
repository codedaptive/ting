//! `include_target`: the reference name of an `<include refid>`, as the fork's `extractMapper` builds it.

/// The qualified name `refid` points at: a dotted refid names another mapper's fragment (`ns.X` is `ns::X`, split
/// at the last dot); a bare one names a fragment of this mapper (`<namespace>::X`), or stays bare without a
/// namespace.
pub(crate) fn include_target(namespace: &str, refid: &str) -> String {
    match refid.rfind('.') {
        Some(dot) => format!("{}::{}", &refid[..dot], &refid[dot + 1..]),
        None if !namespace.is_empty() => format!("{namespace}::{refid}"),
        None => refid.to_string(),
    }
}
