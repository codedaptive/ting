//! `go_var_spec`: the names one `var` or `const` spec declares.

use std::collections::HashMap;
use std::sync::LazyLock;

use regex::Regex;

use crate::add_go_decl::add_go_decl;
use crate::go_capture::go_capture;
use crate::go_window::go_window;
use resolve_go_packages::is_go_ident_byte;
use crate::skip_go_blanks::skip_go_blanks;
use crate::go_decl::GoDecl;
use crate::go_decl_kind::GoDeclKind;
use crate::go_decl_value::GoDeclValue;

/// The type a spec writes after its names, up to an `=`, `;` or the line's end (fork line 3490).
static TYPE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^[ \t]+([^\s=;][^=;\n]*?)[ \t]*(?:[=;\n]|$)").ok());

/// Adds the names of the spec at `at` as locals: `x T`, `a, b = …` (fork `addSpec` and its pattern,
/// `src/resolution/name-matcher.ts:3485-3501`). The names are a comma list followed by an `=` (not `==`), the line's
/// end or the text's end, or by blanks and then a type's start (`*`, `[`, `(`, a letter, `<-`); anything else is no
/// spec. Each name takes the written type, when there is one; with none, an `=` within 40 bytes gives each name its
/// place among the values after it (`var a, b = x, y`).
pub(crate) fn go_var_spec(code: &str, at: usize, decls: &mut HashMap<String, Vec<GoDecl>>) {
    let bytes = code.as_bytes();
    let start = skip_go_blanks(bytes, at);
    let Some(mut end) = ident_end(bytes, start) else { return };
    loop {
        let comma = skip_go_blanks(bytes, end);
        if bytes.get(comma) != Some(&b',') {
            break;
        }
        match ident_end(bytes, skip_go_blanks(bytes, comma + 1)) {
            Some(next) => end = next,
            None => break,
        }
    }
    if !ends_names(bytes, end) {
        return;
    }
    let type_ = go_capture(&TYPE, go_window(code, end, end + 160)).map(str::to_string);
    let values = equals_end(go_window(code, end, end + 40)).filter(|_| type_.is_none()).map(|eq| end + eq);
    let n = code[start..end].split(',').count();
    let mut p = start;
    for (k, part) in code[start..end].split(',').enumerate() {
        let lead = part.len() - part.trim_start().len();
        let decl = GoDecl {
            at: p + lead,
            kind: GoDeclKind::Local,
            body: None,
            type_: type_.clone(),
            from: None,
            callee: None,
            value: values.map(|at| GoDeclValue { at, k, n }),
        };
        add_go_decl(decls, part.trim(), decl);
        p += part.len() + 1;
    }
}

/// The length of a leading `[ \t]*=` that no second `=` follows, the fork's `/^[ \t]*=(?!=)/`.
fn equals_end(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    let eq = skip_go_blanks(bytes, 0);
    (bytes.get(eq) == Some(&b'=') && bytes.get(eq + 1) != Some(&b'=')).then_some(eq + 1)
}

/// The end of the identifier starting at `at`, if one does (`[A-Za-z_]\w*`).
fn ident_end(bytes: &[u8], at: usize) -> Option<usize> {
    let first = *bytes.get(at)?;
    if !(first.is_ascii_alphabetic() || first == b'_') {
        return None;
    }
    let mut end = at + 1;
    while bytes.get(end).is_some_and(|&c| is_go_ident_byte(c)) {
        end += 1;
    }
    Some(end)
}

/// The fork's lookahead after the names: `[ \t]*(?:\n|$|=(?!=))|[ \t]+(?:[*[A-Za-z_(]|<-)`.
fn ends_names(bytes: &[u8], end: usize) -> bool {
    let next = skip_go_blanks(bytes, end);
    match bytes.get(next) {
        None | Some(b'\n') => true,
        Some(b'=') => bytes.get(next + 1) != Some(&b'='),
        Some(&c) if next > end => {
            matches!(c, b'*' | b'[' | b'(' | b'_') || c.is_ascii_alphabetic() || bytes[next..].starts_with(b"<-")
        }
        Some(_) => false,
    }
}
