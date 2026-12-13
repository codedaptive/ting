//! `saved_line`: the tokens-saved line a text answer opens with.

/// `[ccting] saved ≈ N tokens (estimate)`, with N in thousands commas (server spec rule 24).
pub(crate) fn saved_line(tokens_saved: u64) -> String {
    let digits = tokens_saved.to_string();
    let mut grouped = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    format!("[ccting] saved ≈ {grouped} tokens (estimate)")
}
