//! `is_swift_type_call`: is a call name a static call on one type (`TestHelpers.make`)?

use std::sync::OnceLock;

use regex::Regex;

/// A static call on one type (fork `SWIFT_TYPE_CALL`): a capitalized receiver segment, then a lowercase member.
/// `Self.x` names no type of its own; two or more receiver segments are `is_swift_type_path_call`'s.
pub fn is_swift_type_call(name: &str) -> bool {
    static CALL: OnceLock<Regex> = OnceLock::new();
    let call = CALL.get_or_init(|| {
        Regex::new(r"^[A-Z][A-Za-z0-9_]*\.[a-z_][A-Za-z0-9_]*$")
            .expect("the type call pattern is a valid regex")
    });
    !name.starts_with("Self.") && call.is_match(name)
}
