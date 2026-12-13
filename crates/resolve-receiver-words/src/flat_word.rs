//! `flat_word`: a name's letters and digits, compared case aside.

/// A name's letters and digits, lowercased, a trailing number dropped (fork `flatWord`): `executor1` gives `executor`.
pub(crate) fn flat_word(w: &str) -> String {
    let letters: String = w.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    letters
        .trim_end_matches(|c: char| c.is_ascii_digit())
        .to_ascii_lowercase()
}
