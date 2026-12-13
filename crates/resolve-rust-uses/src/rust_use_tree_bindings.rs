//! `rust_use_tree_bindings`: what one `use` tree binds, by the path each binding names.

fn is_word(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// The tree's tokens: identifiers (with an `r#` or `$` prefix), `::`, `{`, `}`, `,` and `*`; anything else is skipped
/// (the fork's `/(?:r#)?\$?[A-Za-z_]\w*|::|[{},*]/g`).
fn tokens(tree: &str) -> Vec<&str> {
    let b = tree.as_bytes();
    let mut out = Vec::new();
    let mut p = 0;
    while p < b.len() {
        let mut q = p;
        if b[q..].starts_with(b"r#") {
            q += 2;
        }
        if b.get(q) == Some(&b'$') {
            q += 1;
        }
        if b.get(q).is_some_and(|&c| c.is_ascii_alphabetic() || c == b'_') {
            let mut e = q + 1;
            while e < b.len() && is_word(b[e]) {
                e += 1;
            }
            out.push(&tree[p..e]);
            p = e;
        } else if b[p..].starts_with(b"::") {
            out.push("::");
            p += 2;
        } else if matches!(b[p], b'{' | b'}' | b',' | b'*') {
            out.push(&tree[p..p + 1]);
            p += 1;
        } else {
            p += 1;
        }
    }
    out
}

/// The reader of one tree over the tokens: what it has bound so far.
struct Reader<'t> {
    tokens: Vec<&'t str>,
    i: usize,
    out: Vec<(Vec<String>, Option<String>)>,
}

/// Reads one tree under `prefix`: a path, then a `{ … }` group, a `*`, or an `as` alias.
fn read(r: &mut Reader, prefix: &[String]) {
    let mut segs = prefix.to_vec();
    while r.i < r.tokens.len() {
        let t = r.tokens[r.i];
        match t {
            "::" => r.i += 1,
            "*" => {
                r.i += 1;
                r.out.push((segs, None));
                return;
            }
            "{" => {
                r.i += 1;
                while r.i < r.tokens.len() && r.tokens[r.i] != "}" {
                    let before = r.i;
                    read(r, &segs);
                    if r.tokens.get(r.i) == Some(&",") || r.i == before {
                        r.i += 1;
                    }
                }
                r.i += 1;
                return;
            }
            "," | "}" => break,
            "as" if segs.len() > prefix.len() => break,
            _ => {
                segs.push(t.strip_prefix("r#").unwrap_or(t).to_string());
                r.i += 1;
                if r.tokens.get(r.i) != Some(&"::") {
                    break;
                }
            }
        }
    }
    if segs.len() == prefix.len() {
        return;
    }
    let mut local: Option<String> = None;
    if r.tokens.get(r.i) == Some(&"as") {
        local = r.tokens.get(r.i + 1).map(|s| s.to_string());
        r.i += 2;
    }
    // `watch::{self, …}` binds the module itself.
    if segs.last().is_some_and(|s| s == "self") {
        segs.pop();
    }
    let local = local.or_else(|| segs.last().cloned());
    let valid = |l: &str| l != "_" && l.bytes().next().is_some_and(|c| c.is_ascii_alphabetic() || c == b'_') && l.bytes().all(is_word);
    if let Some(local) = local.filter(|l| !segs.is_empty() && valid(l)) {
        r.out.push((segs, Some(local)));
    }
}

/// What one `use` tree binds, by the path each binding names (the fork's `rustUseTreeBindings`): `::index::{
/// watch::{self, Receiver as Rx}, *}` binds `watch` to `crate::sync::watch` and `Rx` to `crate::sync::watch::Receiver`,
/// and globs `::index` (local `None`). An `_` alias binds nothing.
pub(crate) fn rust_use_tree_bindings(tree: &str) -> Vec<(Vec<String>, Option<String>)> {
    let mut r = Reader { tokens: tokens(tree), i: 0, out: Vec::new() };
    while r.i < r.tokens.len() {
        let before = r.i;
        read(&mut r, &[]);
        if r.i == before {
            r.i += 1;
        }
    }
    r.out
}
