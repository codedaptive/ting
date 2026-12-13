//! Parses the trace the done-9.sh git shim appends to.
use super::GitCall;

/// The calls in `text`, one per line `<chain>\t<args>`: chain is the ancestor commands' base names from the parent
/// up joined by ',', args the git arguments joined by the unit separator '\x1f'. Blank lines are skipped; a line with
/// no tab is a chain with no arguments, and an empty field is an empty list.
pub fn read_git_trace(text: &str) -> Vec<GitCall> {
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let (chain, args) = line.split_once('\t').unwrap_or((line, ""));
            GitCall { chain: fields(chain, ','), args: fields(args, '\x1f') }
        })
        .collect()
}

fn fields(text: &str, separator: char) -> Vec<String> {
    if text.is_empty() {
        return Vec::new();
    }
    text.split(separator).map(str::to_string).collect()
}
