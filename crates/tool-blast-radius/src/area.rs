//! `Area`: the changed files of one directory and their test signal.

use super::AreaTests;

/// The changed non-test files of one directory, keyed by directory and labelled from its seeds' names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Area {
    /// The label the report shows for the area.
    pub label: String,
    /// The directory that keys the area.
    pub key: String,
    /// The area's changed files, sorted.
    pub files: Vec<String>,
    /// How many seeds the area's files hold.
    pub seeds: u32,
    /// The area's test signal.
    pub tests: AreaTests,
    /// Test files with an edge into a seed of the area, sorted.
    pub test_files: Vec<String>,
    /// The test files of `test_files` the diff changed, sorted.
    pub changed_test_files: Vec<String>,
    /// Behavioural seeds some test file reaches.
    pub reached: u32,
    /// Seeds that are behaviour: functions, methods, classes and components. Reach is measured over these only.
    pub behavioural: u32,
    /// Names of the behavioural seeds no test file reaches.
    pub unreached: Vec<String>,
    /// Names of the area's seeds, behaviour before types, then the most-depended-on first.
    pub seed_names: Vec<String>,
}
