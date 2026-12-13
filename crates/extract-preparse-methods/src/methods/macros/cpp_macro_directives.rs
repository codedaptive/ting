//! `cpp_macro_directives`: the fork's `cppMacroDirectives`.

use std::sync::LazyLock;

use regex::bytes::Regex;

use super::{without_line_comment, CppMacro};
use ::source_files::js::js_regex;
use ::source_files::js::js_replace_all;
use ::source_files::js::js_trim_units;
use ::source_files::js::js_view;

/// The function-like `#define`s among the `directives` of `units` (each a `[start, end)` from `cpp_code_scan`, so
/// none in a comment or a literal) and the `#undef`s, in order: continuations spliced and `/* … */` comments made
/// a space, then the trailing `//` comment cut. A variadic macro (a parameter ending in `...`) is left out.
pub(crate) fn cpp_macro_directives(units: &[u16], directives: &[(usize, usize)]) -> (Vec<CppMacro>, Vec<(String, usize)>) {
    static SPLICE: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"\\\r?\n", ""));
    static BLOCK: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"/\*[\s\S]*?\*/", ""));
    static DEFINE: LazyLock<Option<Regex>> =
        LazyLock::new(|| js_regex(r"^#[ \t]*define[ \t]+([A-Za-z_]\w*)\(([^)]*)\)", ""));
    static UNDEF: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"^#[ \t]*undef[ \t]+([A-Za-z_]\w*)", ""));
    let (mut macros, mut undefs) = (Vec::new(), Vec::new());
    let (Some(splice), Some(block), Some(define), Some(undef)) = (&*SPLICE, &*BLOCK, &*DEFINE, &*UNDEF) else {
        return (macros, undefs);
    };
    let space = |_: &[u16]| vec![u16::from(b' ')];
    for &(at, end) in directives {
        let spliced = js_replace_all(&js_replace_all(&units[at..end], splice, space), block, space);
        let text = without_line_comment(&spliced);
        let view = js_view(text);
        let string = |r: std::ops::Range<usize>| String::from_utf16_lossy(&text[r]);
        if let Some(m) = define.captures(&view) {
            let (Some(whole), Some(name), Some(list)) = (m.get(0), m.get(1), m.get(2)) else { continue };
            let params: Vec<String> = text[list.range()]
                .split(|&u| u == u16::from(b','))
                .map(|p| String::from_utf16_lossy(js_trim_units(p)))
                .filter(|p| !p.is_empty())
                .collect();
            if !params.iter().any(|p| p.ends_with("...")) {
                macros.push(CppMacro { name: string(name.range()), params, body: text[whole.end()..].to_vec(), at });
            }
            continue;
        }
        if let Some(name) = undef.captures(&view).and_then(|m| m.get(1)) {
            undefs.push((string(name.range()), at));
        }
    }
    (macros, undefs)
}
