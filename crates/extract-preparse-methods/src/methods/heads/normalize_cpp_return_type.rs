//! `normalize_cpp_return_type`: the fork's `normalizeCppReturnType` (`languages/c-cpp.ts`).

use std::sync::LazyLock;

use regex::bytes::Regex;

use ::source_model::js::js_regex;
use ::source_model::js::js_replace_all;
use ::source_model::js::js_trim_units;
use ::source_model::js::js_view;

/// Built-in and other non-class return types, which no method is called on (the fork's `CPP_NON_CLASS_RETURN`).
const NON_CLASS: [&str; 28] = [
    "void", "bool", "char", "short", "int", "long", "float", "double", "unsigned", "signed", "size_t", "ssize_t", "auto",
    "wchar_t", "char8_t", "char16_t", "char32_t", "int8_t", "int16_t", "int32_t", "int64_t", "uint8_t", "uint16_t",
    "uint32_t", "uint64_t", "intptr_t", "uintptr_t", "nullptr_t",
];

/// The bare class name a C++ return type `raw` could be called on: a smart pointer or optional unwrapped to its
/// element (`std::unique_ptr<Widget>` is `Widget`), then cv-qualifiers, `typename` and the class keys, template
/// arguments, `*` and `&` and the namespace qualifiers dropped. None for a built-in type, `auto`, an empty text or
/// anything that is no identifier.
pub fn normalize_cpp_return_type(raw: &[u16]) -> Option<String> {
    static WRAPPER: LazyLock<Option<Regex>> = LazyLock::new(|| {
        js_regex(r"\b(?:std\s*::\s*)?(?:unique_ptr|shared_ptr|weak_ptr|optional)\s*<\s*([^,>]+?)\s*>", "")
    });
    static DROPS: LazyLock<[Option<Regex>; 4]> = LazyLock::new(|| {
        [r"\b(?:const|volatile|typename|struct|class|enum)\b", r"<[^>]*>", r"[*&]+", r"\s+"].map(|p| js_regex(p, ""))
    });
    let mut t = js_trim_units(raw).to_vec();
    if t.is_empty() {
        return None;
    }
    let view = js_view(&t);
    if let Some(inner) = WRAPPER.as_ref().and_then(|re| re.captures(&view)).and_then(|m| m.get(1)) {
        t = t[inner.range()].to_vec();
    }
    for re in DROPS.iter().flatten() {
        t = js_replace_all(&t, re, |_| vec![u16::from(b' ')]);
    }
    let t = String::from_utf16_lossy(js_trim_units(&t));
    let last = t.split("::").filter(|s| !s.is_empty()).last()?;
    let ident = last.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && last.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    (ident && !NON_CLASS.contains(&last)).then(|| last.to_string())
}
