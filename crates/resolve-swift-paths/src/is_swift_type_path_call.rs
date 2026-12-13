//! `is_swift_type_path_call`: is a call name a path through types (`API.PackageController.GetRoute.query`)?

use std::sync::OnceLock;

use regex::Regex;

/// A call through a type path (fork `SWIFT_TYPE_PATH_CALL`): at least two capitalized segments before the member (the
/// extractor keeps the path only for those). `Self.x` names no type of its own.
pub fn is_swift_type_path_call(name: &str) -> bool {
    static PATH: OnceLock<Regex> = OnceLock::new();
    let path = PATH.get_or_init(|| {
        Regex::new(r"^[A-Z][A-Za-z0-9_]*(?:\.[A-Z][A-Za-z0-9_]*)+\.[A-Za-z_][A-Za-z0-9_]*$")
            .expect("the type path pattern is a valid regex")
    });
    !name.starts_with("Self.") && path.is_match(name)
}
