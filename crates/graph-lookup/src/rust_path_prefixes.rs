//! `RUST_PATH_PREFIXES`: Rust path segments that name no directory.

/// `crate::x`, `super::y`, `self::z`: a qualifier made of these alone names no module.
pub const RUST_PATH_PREFIXES: [&str; 3] = ["crate", "super", "self"];
