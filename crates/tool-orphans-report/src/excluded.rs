//! `Excluded`: the added symbols left out of both lists, counted by the rule that left them out.

/// The fork's `OrphansReport.excluded`: added symbols excluded as tests (or code nested in one), as implementations
/// or requirements of a used interface, as constructors of used types, and as program entry points.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Excluded {
    pub test: usize,
    pub implementation: usize,
    pub constructor: usize,
    pub entry: usize,
}
