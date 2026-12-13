//! `leading_declaration_follows`: the lookahead of the fork's `CPP_LEADING_ATTR_RE`.

use super::cpp_angle_args_end;
use ::source_files::js::is_js_space;
use ::source_files::js::word_end;

/// Declaration keywords that cannot follow a type name.
const KEYWORDS: &[&[u8]] = &[
    b"static", b"inline", b"virtual", b"explicit", b"constexpr", b"consteval", b"constinit", b"friend", b"extern",
    b"thread_local", b"mutable", b"typedef", b"using", b"template", b"typename", b"class", b"struct", b"union",
    b"enum", b"void", b"bool", b"char", b"char8_t", b"char16_t", b"char32_t", b"wchar_t", b"short", b"int", b"long",
    b"float", b"double", b"signed", b"unsigned", b"auto", b"decltype", b"return",
];

/// Whether what stands at `p` cannot follow a type name, so the macros before it are attributes: a declaration
/// keyword, `[[`, an out-of-line constructor or destructor (`Any::Impl_::Impl_(`, `Any::~Any(`), or a whole
/// declaration of its own, a type and then the declared name (`Type name(`, `ns::Type<T>* name;`, `const T& x =`).
pub(crate) fn leading_declaration_follows(code: &[u8], p: usize) -> bool {
    KEYWORDS.contains(&&code[p..word_end(code, p)])
        || code[p..].starts_with(b"[[")
        || constructor(code, p)
        || declaration(code, p)
}

fn skip(code: &[u8], mut i: usize) -> usize {
    while i < code.len() && is_js_space(code[i]) {
        i += 1;
    }
    i
}

fn ident(code: &[u8], i: usize) -> Option<usize> {
    code.get(i).filter(|b| b.is_ascii_alphabetic() || **b == b'_').map(|_| word_end(code, i))
}

/// `[A-Za-z_]\w*` equal to `word`, followed by `tail` (`\s+` when true, `\b` otherwise): past it.
fn keyword(code: &[u8], i: usize, words: &[&[u8]], spaced: bool) -> Option<usize> {
    let end = word_end(code, i);
    if !words.contains(&&code[i..end]) {
        return None;
    }
    let after = skip(code, end);
    (!spaced || after > end).then_some(if spaced { after } else { end })
}

/// `(?:[A-Za-z_]\w*\s*::\s*)*([A-Za-z_]\w*)\s*::\s*~?\3\s*\(`.
fn constructor(code: &[u8], p: usize) -> bool {
    let mut names: Vec<(&[u8], bool)> = Vec::new();
    let mut i = p;
    let mut tilde = false;
    loop {
        let Some(end) = ident(code, i) else { return false };
        names.push((&code[i..end], tilde));
        let next = skip(code, end);
        if !code[next..].starts_with(b"::") {
            let n = names.len();
            let opens = code.get(next) == Some(&b'(');
            let earlier_tilde = names[..n - 1].iter().any(|n| n.1);
            return opens && n >= 2 && !earlier_tilde && names[n - 1].0 == names[n - 2].0;
        }
        i = skip(code, next + 2);
        tilde = code.get(i) == Some(&b'~');
        if tilde {
            i += 1;
        }
    }
}

/// The ends of a type name's chain at `i` (`(?:::\s*)?NAME(?:\s*ARGS)?(?:\s*::\s*NAME(?:\s*ARGS)?)*`), each
/// prefix of the chain one end, the longest last.
fn type_name_ends(code: &[u8], mut i: usize) -> Vec<usize> {
    if code[i..].starts_with(b"::") {
        i = skip(code, i + 2);
    }
    let mut ends = Vec::new();
    if keyword(code, i, &[b"const", b"volatile", b"operator", b"return"], false).is_some() {
        return ends;
    }
    loop {
        let Some(mut end) = ident(code, i) else { return ends };
        end = cpp_angle_args_end(code, skip(code, end)).unwrap_or(end);
        ends.push(end);
        let colons = skip(code, end);
        if !code[colons..].starts_with(b"::") {
            return ends;
        }
        i = skip(code, colons + 2);
    }
}

/// The fork's declaration alternative: cv qualifiers, a type name, a cv qualifier, `*`/`&` or a space, a cv
/// qualifier, then the declared name.
fn declaration(code: &[u8], p: usize) -> bool {
    let cv: &[&[u8]] = &[b"const", b"volatile"];
    let mut i = p;
    while let Some(next) = keyword(code, i, cv, true) {
        i = next;
    }
    type_name_ends(code, i).into_iter().rev().any(|type_end| {
        let qualified = keyword(code, skip(code, type_end), cv, false);
        [qualified, Some(type_end)].into_iter().flatten().any(|q| {
            let s = skip(code, q);
            let stars = s + code[s..].iter().take_while(|&&b| b == b'*' || b == b'&').count();
            let seps = [(stars > s).then(|| skip(code, stars)), (s > q).then_some(s)];
            seps.into_iter().flatten().any(|e| {
                [keyword(code, e, cv, true), Some(e)].into_iter().flatten().any(|d| declared_name(code, d))
            })
        })
    })
}

/// `(?:(?:::\s*)?~?[A-Za-z_]\w*(?:\s*::\s*~?[A-Za-z_]\w*)*\s*[(;=[{]|operator\b)` at `d`.
fn declared_name(code: &[u8], d: usize) -> bool {
    let mut i = if code[d..].starts_with(b"::") { skip(code, d + 2) } else { d };
    loop {
        if code.get(i) == Some(&b'~') {
            i += 1;
        }
        let Some(end) = ident(code, i) else { break };
        let colons = skip(code, end);
        if code[colons..].starts_with(b"::") {
            i = skip(code, colons + 2);
            continue;
        }
        if matches!(code.get(colons), Some(b'(' | b';' | b'=' | b'[' | b'{')) {
            return true;
        }
        break;
    }
    keyword(code, d, &[b"operator"], false).is_some()
}
