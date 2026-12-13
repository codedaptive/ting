//! `CommanderScan`: what `commander_scan` read from one command line.
//! Data only, so it has no sibling test (charter exemption for data-only types).

/// The options a scan read, in order, as each one's declaration and value (`None` for a switch), and the
/// positional tokens, in order.
pub struct CommanderScan<'d> {
    pub options: Vec<(&'d str, Option<String>)>,
    pub positionals: Vec<String>,
    /// A declaration with the word `--help` was read as a switch, not as another option's value.
    pub help: bool,
}
