//! `type_names`: the fork's `RazorExtractor.typeNames`.

use ::source_model::js::is_js_space;
use ::source_model::js::js_trim;

/// The capitalized type names in the type expression `expr` (a `js_view`): split at runs of `<`, `>`, `,` and
/// spaces (`Bar<Foo, Baz>` gives `Bar`, `Foo`, `Baz`), each reduced to its `last_segment`, kept when it matches
/// `^[A-Z][A-Za-z0-9_]*$`. Lowercase names and keywords drop out.
pub(crate) fn type_names(expr: &[u8]) -> Vec<String> {
    expr.split(|&b| b == b'<' || b == b'>' || b == b',' || is_js_space(b))
        .map(|raw| last_segment(js_trim(raw)))
        .filter(|seg| {
            seg.first().is_some_and(u8::is_ascii_uppercase)
                && seg.iter().all(|&b| b.is_ascii_alphanumeric() || b == b'_')
        })
        .map(|seg| String::from_utf8_lossy(seg).into_owned())
        .collect()
}

/// What follows the last `.` of `name` (`App.ViewModels.RegisterModel` gives `RegisterModel`); all of it without one.
pub(crate) fn last_segment(name: &[u8]) -> &[u8] {
    name.iter().rposition(|&b| b == b'.').map_or(name, |dot| &name[dot + 1..])
}
