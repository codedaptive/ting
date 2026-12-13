//! `unlinked_callers_note`: the note a callers answer with no linked caller carries when the index holds failed
//! references with the asked name.

/// The most sites the note lists; the rest are counted on one `… +N more` line.
const SHOWN: usize = 5;

/// The note for `sites` (each a failed reference's file path and line) named `name`, listing the first five sites
/// in the given order; empty when there are none.
pub fn unlinked_callers_note(name: &str, sites: &[(String, u32)]) -> String {
    let head = match sites.len() {
        0 => return String::new(),
        1 => format!("> 1 reference named \"{name}\" was not linked to any definition; it may be a caller:"),
        n => format!(
            "> {n} references named \"{name}\" were not linked to any definition; callers may be among them:"
        ),
    };
    let mut lines = vec![head];
    lines.extend(sites.iter().take(SHOWN).map(|(path, line)| format!("> - {path}:{line}")));
    if sites.len() > SHOWN {
        lines.push(format!("> - … +{} more", sites.len() - SHOWN));
    }
    lines.join("\n")
}
