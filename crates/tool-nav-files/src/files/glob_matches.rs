//! `glob_matches`: whether a path matches a `files` glob, as the fork's `globToRegex` decides.

/// One piece of a glob.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Piece {
    /// `**`: any run of characters, `/` included (the regex `.*`, which stops at a line break).
    AnyPath,
    /// `*`: any run of characters but `/`.
    AnyName,
    /// `?`: one character but `/`.
    One,
    /// Any other character, literally.
    Char(u16),
}

/// The fork's `globToRegex(pattern).test(path)`: `**` matches anything, `*` anything within one path segment, `?`
/// one character but `/`, and every other character itself. The regex is not anchored, so a pattern matches when it
/// matches anywhere in the path (`*.ts` matches `a.tsx` and `x.ts.bak`); this is the fork's behaviour, kept.
/// Characters are compared as UTF-16 code units, as JavaScript's regex without the `u` flag compares them.
pub fn glob_matches(pattern: &str, path: &str) -> bool {
    let pieces = pieces(pattern);
    let text: Vec<u16> = path.encode_utf16().collect();
    let mut memo = vec![None; (pieces.len() + 1) * (text.len() + 1)];
    (0..=text.len()).any(|start| matches_from(&pieces, &text, 0, start, &mut memo))
}

fn pieces(pattern: &str) -> Vec<Piece> {
    let units: Vec<u16> = pattern.encode_utf16().collect();
    let (star, question) = (u16::from(b'*'), u16::from(b'?'));
    let mut out = Vec::new();
    let mut i = 0;
    while i < units.len() {
        if units[i] == star && units.get(i + 1) == Some(&star) {
            out.push(Piece::AnyPath);
            i += 2;
            continue;
        }
        out.push(match units[i] {
            u if u == star => Piece::AnyName,
            u if u == question => Piece::One,
            u => Piece::Char(u),
        });
        i += 1;
    }
    out
}

/// Whether `pieces[p..]` matches a prefix of `text[t..]`, memoised by `(p, t)`.
fn matches_from(
    pieces: &[Piece],
    text: &[u16],
    p: usize,
    t: usize,
    memo: &mut [Option<bool>],
) -> bool {
    let key = p * (text.len() + 1) + t;
    if let Some(known) = memo[key] {
        return known;
    }
    let slash = u16::from(b'/');
    let result = match pieces.get(p) {
        None => true,
        Some(Piece::Char(c)) => {
            text.get(t) == Some(c) && matches_from(pieces, text, p + 1, t + 1, memo)
        }
        Some(Piece::One) => {
            text.get(t).is_some_and(|&u| u != slash)
                && matches_from(pieces, text, p + 1, t + 1, memo)
        }
        Some(&run) => {
            let stops = |u: u16| match run {
                Piece::AnyName => u == slash,
                _ => matches!(u, 0x0A | 0x0D | 0x2028 | 0x2029),
            };
            let end = text[t..]
                .iter()
                .position(|&u| stops(u))
                .map_or(text.len(), |n| t + n);
            (t..=end).any(|k| matches_from(pieces, text, p + 1, k, memo))
        }
    };
    memo[key] = Some(result);
    result
}
