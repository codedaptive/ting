//! `blank_kotlin_fun_interface`: the fork's `blankKotlinFunInterface` (`languages/kotlin.ts`).

use std::sync::LazyLock;

use regex::bytes::Regex;

use ::source_files::js::index_of;
use ::source_files::js::js_regex;
use ::source_files::js::js_view;

/// The `fun` of a `fun interface` declaration: at a line start, after optional visibility and multiplatform
/// modifiers (group 1), and followed by `interface` as a whole word.
static FUN_INTERFACE: LazyLock<Option<Regex>> = LazyLock::new(|| {
    js_regex(r"^([ \t]*(?:(?:public|private|internal|protected|expect|actual)[ \t]+)*)fun([ \t]+interface\b)", "m")
});

/// Blank the `fun` of each `fun interface` declaration to three spaces. tree-sitter-kotlin predates functional
/// interfaces (Kotlin 1.4): `fun interface Reply { … }` parses as a broken function declaration whose error recovery
/// swallows the next declaration too; without the `fun` it parses as the plain interface it is. Only a declaration
/// position is touched, and every offset holds.
pub fn blank_kotlin_fun_interface(units: &[u16]) -> Vec<u16> {
    let mut out = units.to_vec();
    let view = js_view(units);
    if index_of(&view, b"interface", 0).is_none() {
        return out;
    }
    let Some(re) = FUN_INTERFACE.as_ref() else {
        return out;
    };
    for fun in re.captures_iter(&view).filter_map(|caps| caps.get(1)).map(|before| before.end()) {
        out[fun..fun + 3].fill(u16::from(b' '));
    }
    out
}
