//! `get_section`: the lines of a TOML section.

/// Whether a trimmed line is a table header as the fork reads one (`/^\[[^\]]+\]$/`): `[x]`, `[a.b]`. An array table
/// (`[[bin]]`) is none, so it ends no section.
fn is_header(line: &str) -> bool {
    line.len() > 2
        && line.starts_with('[')
        && line.ends_with(']')
        && !line[1..line.len() - 1].contains(']')
}

/// The lines of the `[name]` section of a manifest, up to the next table header, joined by `\n` (the fork's
/// `getSection`); `None` when the manifest has no such section.
pub(super) fn get_section(content: &str, name: &str) -> Option<String> {
    let header = format!("[{name}]");
    let mut lines = content.split('\n');
    lines.find(|l| l.trim() == header)?;
    let body: Vec<&str> = lines.take_while(|l| !is_header(l.trim())).collect();
    Some(body.join("\n"))
}
