//! `objc_member_property`: the property one whole `@property` declaration declares.

use std::sync::LazyLock;

use regex::Regex;

use crate::objc_member_type::OBJC_MEMBER_TYPE;

/// A property, past attribute macros and its attribute list (fork `OBJC_PROPERTY_RE`, name-matcher.ts:8489-8491):
/// `@property OF_NULLABLE_PROPERTY (readonly, nonatomic) OFString *host;`. Group 1 is the class, group 2 the name.
static PROPERTY: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(&format!(
        r"^\s*@property(?-u:\b)\s*(?:[A-Z][A-Z0-9_]+\s*)*(?:\([^)]*\)\s*)?(?:(?:nullable|nonnull|null_unspecified|__kindof)\s+)*{OBJC_MEMBER_TYPE}\s*(?:(?:_Nullable|_Nonnull|const)\s+)*([A-Za-z0-9_]+)"
    ))
    .ok()
});

/// The (name, class) a `@property` declaration, its lines joined, declares (fork name-matcher.ts:8580); `None` for
/// one of no class pointer type (`@property int count;`, `@property id delegate;`).
pub(crate) fn objc_member_property(declaration: &str) -> Option<(String, String)> {
    let c = PROPERTY.as_ref()?.captures(declaration)?;
    Some((c[2].to_string(), c[1].to_string()))
}
