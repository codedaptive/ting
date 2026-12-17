// codechi:test zut
//! Tests of `seed_error_display`: unit cases.

use super::SeedError;
use std::path::PathBuf;

#[test]
fn s124_display_includes_each_variants_path_or_reason() {
    let cases = [
        (SeedError::NoSourceIndex(PathBuf::from("/source/index")), "/source/index"),
        (SeedError::TargetTaken(PathBuf::from("/target/taken")), "/target/taken"),
        (SeedError::TargetLocked(PathBuf::from("/target/locked")), "/target/locked"),
        (SeedError::SourceBusy("busy reason".into()), "busy reason"),
        (SeedError::Io("io reason".into()), "io reason"),
        (SeedError::Store("store reason".into()), "store reason"),
    ];
    for (error, expected) in cases {
        assert!(error.to_string().contains(expected), "{error}");
    }
}
