//! `pick_mode`: the interactive question of what to wire.

use super::install_mode::InstallMode;
use std::io::{BufRead, Write};

/// Asks for 1 (skill), 2 (MCP server) or 3 (both); any other answer, an empty line or the end of input means both.
pub fn pick_mode(input: &mut dyn BufRead, out: &mut dyn Write) -> InstallMode {
    let _ = writeln!(out, "Wire: 1. skill  2. MCP server  3. both [3]");
    let mut line = String::new();
    let _ = input.read_line(&mut line);
    match line.trim() {
        "1" => InstallMode::Skill,
        "2" => InstallMode::Mcp,
        _ => InstallMode::Both,
    }
}
