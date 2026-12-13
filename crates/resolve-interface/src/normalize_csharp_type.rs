//! `normalize_csharp_type`: a C# parameter type as overrides compare it (4fdda779, override-parameters.ts:27-32,
//! :303-316).

/// C#'s keyword for each BCL type it aliases: `String key` and `string key` are one parameter type.
const CSHARP_KEYWORD_TYPES: [(&str, &str); 17] = [
    ("String", "string"),
    ("Object", "object"),
    ("Boolean", "bool"),
    ("Byte", "byte"),
    ("SByte", "sbyte"),
    ("Char", "char"),
    ("Decimal", "decimal"),
    ("Double", "double"),
    ("Single", "float"),
    ("Int16", "short"),
    ("UInt16", "ushort"),
    ("Int32", "int"),
    ("UInt32", "uint"),
    ("Int64", "long"),
    ("UInt64", "ulong"),
    ("IntPtr", "nint"),
    ("UIntPtr", "nuint"),
];

/// A type as overrides compare it: whitespace collapsed, alias and namespace qualifiers dropped
/// (`global::System.Collections.Generic.List<System.String>` is `List<string>`), BCL names as their keywords, and a
/// space kept only between two words (`ref int`).
pub(crate) fn normalize_csharp_type(ty: &str) -> String {
    let t = ty.split_ascii_whitespace().collect::<Vec<_>>().join(" ");
    let b = t.as_bytes();
    let is_word = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c == b'$';
    let mut out = String::with_capacity(t.len());
    let mut i = 0;
    while i < b.len() {
        if !is_word(b[i]) {
            let keep = b[i] != b' '
                || (i > 0 && is_word(b[i - 1]) && b.get(i + 1).is_some_and(|&c| is_word(c)));
            if keep {
                out.push(char::from(b[i]));
            }
            i += 1;
            continue;
        }
        let end = i + b[i..].iter().take_while(|&&c| is_word(c)).count();
        let word = &t[i..end];
        if let Some(next) = qualifier_end(b, end).filter(|_| !b[i].is_ascii_digit()) {
            i = next;
            continue;
        }
        out.push_str(
            CSHARP_KEYWORD_TYPES
                .iter()
                .find(|(bcl, _)| *bcl == word)
                .map_or(word, |(_, kw)| kw),
        );
        i = end;
    }
    out
}

/// Where the type a qualifier names starts, when the word ending at `end` is one: followed by `::`, or by `.` and a
/// name.
fn qualifier_end(b: &[u8], end: usize) -> Option<usize> {
    let skip = |mut i: usize| {
        while b.get(i) == Some(&b' ') {
            i += 1;
        }
        i
    };
    let at = skip(end);
    let after = if b[at..].starts_with(b"::") {
        skip(at + 2)
    } else if b.get(at) == Some(&b'.') {
        let next = skip(at + 1);
        b.get(next)
            .filter(|c| c.is_ascii_alphabetic() || matches!(c, b'_' | b'$'))?;
        next
    } else {
        return None;
    };
    Some(after)
}
