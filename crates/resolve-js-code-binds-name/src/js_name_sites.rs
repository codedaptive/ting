//! Whether a mention of a name could be a declaration's or a parameter's (4fdda779 name-matcher.ts:13743-13775).
//!
//! Offsets are bytes. Every test here is on ASCII or on "past ASCII" (`>= 128`), and a char past ASCII is bytes
//! `>= 128` throughout, so the answers are the fork's, which reads UTF-16 units.


/// ASCII blank (name-matcher.ts:13743-13744). Past ASCII is left to the patterns.
fn is_js_blank(code: u8) -> bool {
    code == 32 || (9..=13).contains(&code)
}

/// Whether the mention ending at `end` is followed as a parameter's name is: `?`, `:`, `=`, `,` or `)`
/// (name-matcher.ts:13746-13752). Past the text's end nothing follows.
fn js_parameter_may_follow(text: &[u8], end: usize) -> bool {
    let after = end + text[end..].iter().take_while(|&&b| is_js_blank(b)).count();
    text.get(after)
        .is_some_and(|&next| next >= 128 || matches!(next, b'?' | b':' | b'=' | b',' | b')'))
}

/// A name that is not a plain binding name (`^[\w$]+$`, name-matcher.ts:14019) could be anywhere: both stay possible.
pub(crate) fn js_name_sites(text: &str, name: &str) -> JsNameSites {
    let binding = !name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'$');
    if !binding {
        return JsNameSites {
            declaration: true,
            parameter: true,
        };
    }
    let bytes = text.as_bytes();
    let mut sites = JsNameSites {
        declaration: false,
        parameter: false,
    };
    let mut from = 0;
    while let Some(found) = text.get(from..).and_then(|rest| rest.find(name)) {
        let at = from + found;
        let before = if at == 0 { 0 } else { bytes[at - 1] };
        if is_js_blank(before) || before >= 128 {
            sites.declaration = true;
        }
        let opens =
            at == 0 || before >= 128 || matches!(before, b'(' | b',' | b'.') || is_js_blank(before);
        if opens && js_parameter_may_follow(bytes, at + name.len()) {
            sites.parameter = true;
        }
        if sites.declaration && sites.parameter {
            break;
        }
        from = at + 1;
    }
    sites
}

/// Which of `js_code_binds_name`'s two patterns a mention of the name could match.
#[derive(Debug, PartialEq)]
pub(crate) struct JsNameSites {
    pub(crate) declaration: bool,
    pub(crate) parameter: bool,
}
