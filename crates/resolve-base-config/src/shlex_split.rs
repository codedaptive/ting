//! `shlex_split`: a compile command's words (fork `shlexSplit`, import-resolver.ts:1792-1823).

/// The whitespace-separated words of `cmd`. A word that starts with `"` runs to the next unescaped `"` (a `\` there
/// takes the next character as it is); one that starts with `'` runs to the next `'`. Quotes inside a word are kept as
/// written, as the fork's minimal split keeps them.
pub(super) fn shlex_split(cmd: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut chars = cmd.chars().peekable();
    while let Some(&first) = chars.peek() {
        if first.is_whitespace() {
            chars.next();
            continue;
        }
        let mut word = String::new();
        match first {
            '"' => {
                chars.next();
                while let Some(c) = chars.next() {
                    match c {
                        '"' => break,
                        '\\' => word.extend(chars.next()),
                        c => word.push(c),
                    }
                }
            }
            '\'' => {
                chars.next();
                word.extend(chars.by_ref().take_while(|&c| c != '\''));
            }
            _ => {
                while let Some(c) = chars.next_if(|c| !c.is_whitespace()) {
                    word.push(c);
                }
            }
        }
        words.push(word);
    }
    words
}
