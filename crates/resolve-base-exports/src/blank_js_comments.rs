//! `blank_js_comments`: comments blanked out, offsets and lines kept.

/// `src` with every `//` and `/* */` comment replaced by spaces (newlines stay), so a position in the result is a
/// position in the source and line numbers hold. Strings (`"`, `'` and template literals) are skipped over: a regular
/// string ends at a newline, a template may span lines (fork `stripCommentsForRegex`, JavaScript and TypeScript).
pub fn blank_js_comments(src: &str) -> String {
    let chars: Vec<char> = src.chars().collect();
    let mut out = chars.clone();
    let n = chars.len();
    let blank = |out: &mut Vec<char>, from: usize, to: usize| {
        for slot in out.iter_mut().take(to).skip(from) {
            if *slot != '\n' {
                *slot = ' ';
            }
        }
    };
    let mut i = 0;
    while i < n {
        let next = chars.get(i + 1).copied();
        match (chars[i], next) {
            ('/', Some('*')) => {
                let start = i;
                i += 2;
                while i < n && !(chars[i] == '*' && chars.get(i + 1) == Some(&'/')) {
                    i += 1;
                }
                i = (i + 2).min(n);
                blank(&mut out, start, i);
            }
            ('/', Some('/')) => {
                let start = i;
                while i < n && chars[i] != '\n' {
                    i += 1;
                }
                blank(&mut out, start, i);
            }
            (quote @ ('"' | '\'' | '`'), _) => {
                i += 1;
                while i < n && chars[i] != quote {
                    if chars[i] == '\\' && i + 1 < n {
                        i += 2;
                        continue;
                    }
                    if quote != '`' && chars[i] == '\n' {
                        break;
                    }
                    i += 1;
                }
                if i < n && chars[i] == quote {
                    i += 1;
                }
            }
            _ => i += 1,
        }
    }
    out.into_iter().collect()
}
