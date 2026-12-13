//! `AreaTests`: the test signal of an area.

/// What the tests that reach an area's seeds say about the change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AreaTests {
    /// The diff changed a test file that reaches a seed of the area.
    Changed,
    /// Test files reach the area's seeds, and the diff changed none of them.
    Stale,
    /// No test file reaches the area's seeds.
    Untested,
    /// The area has no behavioural seed (function, method, class or component), so the signal does not apply.
    Na,
}

impl AreaTests {
    /// The test signal as the report prints it.
    pub fn as_str(self) -> &'static str {
        match self {
            AreaTests::Changed => "changed",
            AreaTests::Stale => "stale",
            AreaTests::Untested => "none",
            AreaTests::Na => "na",
        }
    }
}
