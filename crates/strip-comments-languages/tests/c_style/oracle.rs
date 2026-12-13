fn blank(buf: &mut [String], src: &[char], start: usize, end: usize) {
    for k in start..end.min(src.len()) {
        buf[k] = if src[k] == '\n' {
            "\n".into()
        } else {
            " ".repeat(src[k].len_utf8())
        };
    }
}

pub(super) fn oracle(text: &str, single_quotes: bool) -> String {
    let src: Vec<char> = text.chars().collect();
    let n = src.len();
    let at = |k: usize| src.get(k).copied().unwrap_or('\0');
    let mut out: Vec<String> = src.iter().map(|c| c.to_string()).collect();
    let mut i = 0;
    while i < n {
        let (c, c2) = (src[i], at(i + 1));
        if c == '/' && c2 == '*' {
            let start = i;
            i += 2;
            while i < n && !(src[i] == '*' && at(i + 1) == '/') {
                i += 1;
            }
            if i < n {
                i += 2;
            }
            blank(&mut out, &src, start, i);
            continue;
        }
        if c == '/' && c2 == '/' {
            let start = i;
            while i < n && src[i] != '\n' {
                i += 1;
            }
            blank(&mut out, &src, start, i);
            continue;
        }
        if c == '"' || (single_quotes && c == '\'') || c == '`' {
            i += 1;
            while i < n && src[i] != c {
                if src[i] == '\\' && i + 1 < n {
                    i += 2;
                    continue;
                }
                if c != '`' && src[i] == '\n' {
                    break;
                }
                i += 1;
            }
            if i < n && src[i] == c {
                i += 1;
            }
            continue;
        }
        i += 1;
    }
    out.concat()
}
