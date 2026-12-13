//! `ref_rank`: how telling a failed reference is as evidence for a symbol (fork orphans.ts `refRank`).

use super::is_ident_char::is_ident_char;

/// The unresolved-reference check's rank of a failed reference at `path` for a symbol in `s_path`: 0 when the
/// reference's qualifier (its name before the last `.` or `::`) ends, as a whole word, with one of `container_names`
/// (the types containing the symbol: `MootAICommand.run`, `self.cmd.MootAICommand.run`); 1 when the reference is in
/// the symbol's own file; 2 otherwise.
pub fn ref_rank(reference_name: &str, path: &str, s_path: &str, container_names: &[String]) -> u8 {
    let cut = reference_name.rfind('.').max(reference_name.rfind("::"));
    if let Some(cut) = cut.filter(|&cut| cut > 0) {
        let qualifier = &reference_name[..cut];
        let qualified = container_names.iter().any(|container| {
            qualifier
                .strip_suffix(container.as_str())
                .is_some_and(|before| !before.chars().next_back().is_some_and(is_ident_char))
        });
        if qualified {
            return 0;
        }
    }
    if path == s_path {
        1
    } else {
        2
    }
}
