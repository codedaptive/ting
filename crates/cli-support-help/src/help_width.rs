//! The help width commander lays help out at.
//! One constant and no code, so it has no sibling test: a test could only compare the constant with itself. Its
//! value is proven through `commander_help_item`'s tests and the Xiu commands' help tests.

/// Commander's help width when stdout is not a TTY.
pub const HELP_WIDTH: usize = 80;
