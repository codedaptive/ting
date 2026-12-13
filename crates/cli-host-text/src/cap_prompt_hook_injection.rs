//! `cap_prompt_hook_injection`: the fork's `capPromptHookInjection`.

/// The notice a truncated injection ends with: the rest is one `explore` call away.
const TRUNCATED_NOTICE: &str = "\n…(truncated; call explore for the rest)";

/// `text` as it is when it is at most `max` UTF-16 units long (JavaScript's `length`); otherwise its first `max`
/// units followed by the truncation notice. A cut that would split a surrogate pair cuts before the pair, where
/// JavaScript's `slice` would keep half of it.
pub fn cap_prompt_hook_injection(text: &str, max: usize) -> String {
    let mut units = 0;
    let cut = text.char_indices().find(|&(_, c)| {
        units += c.len_utf16();
        units > max
    });
    match cut {
        Some((at, _)) => format!("{}{TRUNCATED_NOTICE}", &text[..at]),
        None => text.to_string(),
    }
}
