// codechi:test zut
//! `resolve_wal_heal_bytes`: `CCTING_WAL_HEAL_MB` read as JavaScript's `Number()` reads it (fork
//! `resolveWalHealBytes`), floored to bytes; anything not a finite positive number is the 64 MiB default.

use super::resolve_wal_heal_bytes::resolve_wal_heal_bytes;

const MIB: u64 = 1024 * 1024;
const DEFAULT: u64 = 64 * MIB;

fn assert_resolves(cases: &[(&str, u64)]) {
    for &(value, expected) in cases {
        assert_eq!(resolve_wal_heal_bytes(Some(value)), expected, "{value:?}");
    }
}

#[test]
fn unset_or_empty_is_64_mib() {
    assert_eq!(DEFAULT, 67_108_864);
    assert_eq!(resolve_wal_heal_bytes(None), DEFAULT);
    assert_eq!(resolve_wal_heal_bytes(Some("")), DEFAULT);
}

#[test]
fn decimal_and_exponent_forms_are_megabytes() {
    assert_resolves(&[
        ("128", 128 * MIB),
        ("0.5", MIB / 2),
        (".5", MIB / 2),
        ("5.", 5 * MIB),
        ("+5", 5 * MIB),
        ("1e1", 10 * MIB),
        ("1E1", 10 * MIB),
        ("2.5e-1", MIB / 4),
    ]);
}

#[test]
fn surrounding_whitespace_is_trimmed() {
    assert_resolves(&[(" 128 ", 128 * MIB), ("\t2\n", 2 * MIB)]);
}

#[test]
fn hex_octal_and_binary_prefixes_are_integers() {
    assert_resolves(&[
        ("0x10", 16 * MIB),
        ("0X10", 16 * MIB),
        ("0o10", 8 * MIB),
        ("0b10", 2 * MIB),
    ]);
}

#[test]
fn fractional_bytes_are_floored() {
    // 0.3 MiB is 314572.8 bytes; a positive value under one byte floors to 0, as the fork's Math.floor does.
    assert_resolves(&[("0.3", 314_572), ("1e-7", 0)]);
}

#[test]
fn a_huge_value_saturates() {
    assert_resolves(&[("1e300", u64::MAX)]);
}

#[test]
fn anything_not_a_finite_positive_number_is_64_mib() {
    assert_resolves(&[
        ("nope", DEFAULT),
        ("-3", DEFAULT),
        ("0", DEFAULT),
        ("-0", DEFAULT),
        ("   ", DEFAULT),
        ("Infinity", DEFAULT),
        ("-Infinity", DEFAULT),
        ("NaN", DEFAULT),
        ("12abc", DEFAULT),
        ("1_000", DEFAULT),
        ("0x", DEFAULT),
        ("-0x10", DEFAULT),
        ("0x1.8", DEFAULT),
    ]);
}
