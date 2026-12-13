//! `is_swift_type_member_call`: is a call name `Type.member` or `A.Type.member`?

use std::sync::OnceLock;

use regex::Regex;

/// A static call on a type, `MyTool.main` or `API.Tool.main` (fork `SWIFT_TYPE_MEMBER_CALL`): one or more capitalized
/// receiver segments, then the member. It covers the calls `is_swift_type_call` and `is_swift_type_path_call` claim,
/// and also a capitalized member after one segment (`Tool.Nested`), which neither does. `Self.x` names no type.
pub(crate) fn is_swift_type_member_call(name: &str) -> bool {
    static CALL: OnceLock<Regex> = OnceLock::new();
    let call = CALL.get_or_init(|| {
        Regex::new(r"^[A-Z][A-Za-z0-9_]*(?:\.[A-Z][A-Za-z0-9_]*)*\.[A-Za-z_][A-Za-z0-9_]*$")
            .expect("the type member pattern is a valid regex")
    });
    !name.starts_with("Self.") && call.is_match(name)
}
