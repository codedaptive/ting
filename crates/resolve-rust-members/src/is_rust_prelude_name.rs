//! `is_rust_prelude_name`: does the Rust prelude put a name in every module?

/// The names the Rust prelude puts in every module (the fork's `RUST_PRELUDE`); a project item of the same name needs a
/// `use` to shadow one.
const RUST_PRELUDE: [&str; 33] = [
    "Ok", "Err", "Some", "None", "Result", "Option", "Box", "Vec", "String", "Default", "Drop", "Iterator",
    "IntoIterator", "From", "Into", "Clone", "Copy", "Send", "Sync", "Sized", "ToString", "ToOwned", "PartialEq", "Eq",
    "PartialOrd", "Ord", "AsRef", "AsMut", "Fn", "FnMut", "FnOnce", "Extend", "drop",
];

/// Whether `name` is one of the Rust prelude's names.
pub fn is_rust_prelude_name(name: &str) -> bool {
    RUST_PRELUDE.contains(&name)
}
