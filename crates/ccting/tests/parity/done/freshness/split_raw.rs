//! A raw answer file split into its streams.
use super::RawAnswer;

/// The streams of `text`, an answer in bin/lib.sh's capture form: stdout, then `--- stderr ---` and stderr when there
/// is any, then `--- exit <code> ---`. A file with no stderr marker is all stdout up to the exit marker.
pub fn split_raw(text: &str) -> RawAnswer {
    let lines: Vec<&str> = text.lines().collect();
    let end = lines
        .iter()
        .rposition(|line| line.starts_with("--- exit ") && line.ends_with(" ---"))
        .unwrap_or(lines.len());
    let marker = lines[..end].iter().position(|line| *line == "--- stderr ---");
    let owned = |part: &[&str]| part.iter().map(|line| line.to_string()).collect::<Vec<_>>();
    match marker {
        Some(at) => RawAnswer {
            stdout: owned(&lines[..at]),
            stderr: owned(&lines[at + 1..end]),
            stderr_line: at + 2,
        },
        None => RawAnswer { stdout: owned(&lines[..end]), stderr: Vec::new(), stderr_line: end + 1 },
    }
}
