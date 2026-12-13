//! `megabytes_fixed_two`: a byte count in megabytes, as the fork prints a database's size.

/// `(bytes / 1024 / 1024).toFixed(2)`: mebibytes with two decimals. The quotient is exact in binary, and
/// `toFixed` rounds an exact tie up (0.125 is "0.13"), where Rust's `{:.2}` rounds it to even ("0.12"), so this
/// rounds in integers: hundredths of a mebibyte, half up.
pub fn megabytes_fixed_two(bytes: u64) -> String {
    const MIB: u128 = 1024 * 1024;
    let hundredths = (u128::from(bytes) * 100 + MIB / 2) / MIB;
    format!("{}.{:02}", hundredths / 100, hundredths % 100)
}
