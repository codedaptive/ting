use ::tree_sitter::Node;

/// Whether `name` starts like a Delphi class (`TFoo`) or interface (`IFoo`).
pub(crate) fn is_delphi_type_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    bytes.len() >= 2 && matches!(bytes[0], b'T' | b'I') && bytes[1].is_ascii_uppercase()
}

/// Whether `text` is one or more of JavaScript's `\w` (an ASCII letter, digit or `_`).
pub(crate) fn is_js_word(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

/// `/^(?:F[A-Z][a-z]|[TE][A-Z][a-z]|[A-Z][A-Z0-9_]*$)/`: a field (`FCount`), a type (`TList`, `EAbort`) or a
/// constant (`MAX_PATH`, `CRLF`), never a routine. A C library's functions keep their own case (`ERR_get_error`).
pub(crate) fn is_pascal_data_name(name: &str) -> bool {
    let b = name.as_bytes();
    let prefixed = b.len() >= 3 && matches!(b[0], b'F' | b'T' | b'E') && b[1].is_ascii_uppercase() && b[2].is_ascii_lowercase();
    let constant = b.first().is_some_and(u8::is_ascii_uppercase)
        && b.iter().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || *c == b'_');
    prefixed || constant
}

/// `Self`, `Result`, the boolean and nil literals and the flow intrinsics, lowercased.
pub(crate) const PASCAL_NOT_ROUTINES: [&str; 8] = ["self", "result", "true", "false", "nil", "exit", "break", "continue"];

/// Whether `lowered` (already lowercased, as the fork's `PASCAL_NOT_ROUTINES.has` takes it) is one of them.
pub(crate) fn is_pascal_not_routine(lowered: &str) -> bool {
    PASCAL_NOT_ROUTINES.contains(&lowered)
}

/// The first named child of `node` whose kind is `kind`.
pub(crate) fn pascal_named_child<'t>(node: Node<'t>, kind: &str) -> Option<Node<'t>> {
    let mut cursor = node.walk();
    let found = node.named_children(&mut cursor).find(|c| c.kind() == kind);
    found
}

/// `text` with every `<` up to the next `>` removed (`TList<T>.Add` is `TList.Add`). A `<` with no `>` after it
/// stays, as the regex finds no match there.
pub(crate) fn strip_angle_groups(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('<') {
        let Some(close) = rest[open..].find('>') else {
            break;
        };
        out.push_str(&rest[..open]);
        rest = &rest[open + close + 1..];
    }
    out.push_str(rest);
    out
}

/// `text` cut at the first `<` that has no line terminator after it (the regex's `.` matches none, and `$` is the
/// end of the text): `add<t>` is `add`.
pub(crate) fn truncate_at_angle(text: &str) -> &str {
    let terminator = text
        .char_indices()
        .rfind(|(_, c)| matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}'))
        .map_or(0, |(at, c)| at + c.len_utf8());
    text[terminator..].find('<').map_or(text, |at| &text[..terminator + at])
}
