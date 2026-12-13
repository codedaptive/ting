//! `build_signature`: the fork's `MyBatisExtractor.buildSignature`.

use super::quoted_attr;

/// The signature of a statement with element name `verb` and attribute text `attrs` (UTF-16 units): `<sql>` for a
/// SQL fragment; otherwise the verb in upper case, then `param=`, `result=` and `databaseId=` for the
/// `parameterType`, `resultType` and `databaseId` attributes present, space-separated. `databaseId` keeps the two
/// statements of a vendor-split pair apart.
pub(crate) fn build_signature(verb: &str, attrs: &[u16]) -> String {
    if verb == "sql" {
        return "<sql>".to_string();
    }
    let mut parts = vec![verb.to_uppercase()];
    for (attr, label) in [("parameterType", "param"), ("resultType", "result"), ("databaseId", "databaseId")] {
        if let Some(value) = quoted_attr(attrs, attr) {
            parts.push(format!("{label}={value}"));
        }
    }
    parts.join(" ")
}
