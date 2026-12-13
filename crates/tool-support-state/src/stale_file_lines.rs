//! `stale_file_lines`: the `Stale:` lines that list an answer's stale files.

/// One `Stale: <path>` line per path in `stale`, in the order given, joined with newlines and with no trailing
/// newline; empty for none. The full list SPEC-codegraph-server rule 53 has every answer give of the stale files it
/// used, where the `stale` completeness reason's detail names only the first five.
pub fn stale_file_lines(stale: &[String]) -> String {
    stale.iter().map(|path| format!("Stale: {path}")).collect::<Vec<_>>().join("\n")
}
