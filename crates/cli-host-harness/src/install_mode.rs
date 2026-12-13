//! `InstallMode`: what install wires into each chosen harness.

/// `Skill` writes the skill file, `Mcp` the `ccting` MCP entry, `Both` both (the `-y` default).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InstallMode {
    Skill,
    Mcp,
    Both,
}
