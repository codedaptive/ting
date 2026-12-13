//! `qualify_statement`: the fork's `MyBatisExtractor.qualifyStatement`.

/// The `<namespace>::<id>` qualified name the MyBatis synthesizer suffix-matches against a Java `<Class>::<method>`,
/// and the display name. Without a namespace (an iBatis `<sqlMap>` with none) the id carries the qualifier as
/// `Map.statement`: split at its last dot (`Account.getById` is `Account::getById`, name `getById`); an id with no
/// dot is both.
pub(crate) fn qualify_statement(namespace: &str, id: &str) -> (String, String) {
    if !namespace.is_empty() {
        return (format!("{namespace}::{id}"), id.to_string());
    }
    match id.rfind('.') {
        Some(dot) => (format!("{}::{}", &id[..dot], &id[dot + 1..]), id[dot + 1..].to_string()),
        None => (id.to_string(), id.to_string()),
    }
}
