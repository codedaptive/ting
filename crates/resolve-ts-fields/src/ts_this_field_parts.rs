//! `ts_this_field_parts`: the field and method of a JS-family call written on `this.<field>`.

use regex::Regex;
use shared_model::Language;
use std::sync::LazyLock;

// Fork `name-matcher.ts`, in its order, with JavaScript's ASCII `\w` written out (Rust's `\w` is Unicode): a private
// field `this.#f.m` (:24453, method `\w+`), an element of a field `this.f[].m` or `this.#f[].m` (:24458), each
// capturing the field as written, then the JS-family `dotMatch` (:24401) with its receiver starting `this.`
// (:24971). A compile error splits no name.
static SHAPES: LazyLock<Result<Vec<Regex>, regex::Error>> = LazyLock::new(|| {
    [
        r"^this\.(#[0-9A-Za-z_$]+)\.([0-9A-Za-z_]+)$",
        r"^this\.(#?[0-9A-Za-z_$]+\[\])\.([0-9A-Za-z_$]+)$",
        r"^this\.([0-9A-Za-z_.]*)\.([0-9A-Za-z_$]+)$",
    ]
    .into_iter()
    .map(Regex::new)
    .collect()
});

/// `(field, method)` of a TypeScript, JavaScript, TSX or JSX reference written on a field of `this` (fork
/// `name-matcher.ts:24448-24459` for the private and element shapes, then :24401 with the `this.` branch
/// :24968-24974; these four languages, not Vue, Svelte or Astro). The field is what follows `this.`: `#next` of
/// `this.#next.register`, `next[]` or `#next[]` of an element call, else the dotted receiver's rest, which may be
/// empty or hold further `.` links. `match_ts_this_field_call` declines every field but a plain name. None for any
/// other language or name.
pub fn ts_this_field_parts(name: &str, language: Language) -> Option<(&str, &str)> {
    if !matches!(language, Language::Typescript | Language::Javascript | Language::Tsx | Language::Jsx) {
        return None;
    }
    let parts = SHAPES.as_ref().ok()?.iter().find_map(|shape| shape.captures(name))?;
    Some((parts.get(1)?.as_str(), parts.get(2)?.as_str()))
}
