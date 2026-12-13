//! `collect_template_header`: the parameter names of the `template <…>` header a C++ declaration starts after.

use std::collections::HashSet;
use std::sync::LazyLock;

use resolve_cpp_syntax::split_cpp_top_level;
use resolve_cpp_syntax::strip_cpp_template_arguments;
use shared_text::utf16_prefix;
use regex::Regex;

/// A `template <…>` header running to the end of the text, with what may come between it and the declaration:
/// attributes, specifiers and macros (`PROTOBUF_NDEBUG_INLINE static`), the fork's pattern (cpp-type-aliases.ts:411).
/// Its `\s` is JavaScript's, spelled `[\s\x{FEFF}&&[^\x{85}]]` (U+FEFF is a space, U+0085 is not); `[\s\S]` is any char.
static HEADER: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(
        r"^template[\s\x{FEFF}&&[^\x{85}]]*<([\s\S]*)>(?:[\s\x{FEFF}&&[^\x{85}]]*(?:\[\[[^\]]*\]\]|(?:static|inline|constexpr|consteval|virtual|explicit|friend|extern)\b|[A-Z][A-Z0-9]*_[A-Z0-9_]*\b(?:[\s\x{FEFF}&&[^\x{85}]]*\([^()]*\))?))*[\s\x{FEFF}&&[^\x{85}]]*$",
    )
    .ok()
});

/// The last identifier of a parameter's declaration (fork `/([A-Za-z_]\w*)\s*$/`, cpp-type-aliases.ts:420, `\w`
/// spelled ASCII and `\s` as JavaScript's, as `HEADER` spells it).
static LAST_NAME: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"([A-Za-z_][A-Za-z0-9_]*)[\s\x{FEFF}&&[^\x{85}]]*$").ok());

/// Adds the name one header parameter declares: `T` of `typename T = int`, `Policy` of `template <typename> class
/// Policy`, `Ts` of `typename... Ts`, `N` of `int N` (fork `addTemplateParameter`, cpp-type-aliases.ts:417-422). An
/// unnamed `typename` or `class` declares none.
fn add_template_parameter(item: &str, names: &mut HashSet<String>) {
    let stripped = strip_cpp_template_arguments(item);
    let declared = stripped.split('=').next().unwrap_or_default();
    let name = LAST_NAME.as_ref().and_then(|re| re.captures(declared)).and_then(|c| c.get(1));
    if let Some(name) = name.map(|m| m.as_str()).filter(|n| !matches!(*n, "typename" | "class")) {
        names.insert(name.to_owned());
    }
}

/// Adds to `names` the parameters of the `template <…>` header that ends where a declaration starts, at 1-based
/// `start_line` and 0-based `start_column` of `lines` (fork `collectTemplateHeader`, cpp-type-aliases.ts:404-414). The header
/// is looked for in the eight lines above and the start line up to the column, counted in UTF-16 units as the kernel
/// writes it and the fork's `slice` cuts: a header can take several lines (fmt's `join` spends four on its parameters'
/// defaults).
pub(crate) fn collect_template_header(
    lines: &[&str],
    start_line: u32,
    start_column: u32,
    names: &mut HashSet<String>,
) {
    let end = (start_line as usize).saturating_sub(1).min(lines.len());
    let mut window: Vec<String> = lines[end.saturating_sub(8)..end].iter().map(|l| l.to_string()).collect();
    window.push(lines.get(end).map_or_else(String::new, |l| utf16_prefix(l, start_column as usize).to_owned()));
    let before = window.join("\n");
    let header = before
        .rfind("template")
        .and_then(|at| HEADER.as_ref()?.captures(&before[at..]))
        .and_then(|c| c.get(1));
    for item in header.map_or_else(Vec::new, |m| split_cpp_top_level(m.as_str())) {
        add_template_parameter(item, names);
    }
}
