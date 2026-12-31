//! Which code a Done 9 site is in, which decides whether it is judged.

/// The kind of code a source file holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    /// Code the product ships: judged.
    Production,
    /// Test code: listed apart, not judged (server spec rule 19 exempts the test helpers that build real repos).
    Test,
    /// A build script or a module it includes: not production code, listed apart, not judged.
    Build,
}
