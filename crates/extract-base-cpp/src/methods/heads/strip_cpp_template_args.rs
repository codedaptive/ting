//! `strip_cpp_template_args`: the fork's `stripCppTemplateArgs` (`languages/c-cpp.ts`).

use ::source_files::js::js_trim_units;

/// `name` without its balanced `<…>` groups, wherever they stand and however deep (`ns::Tpl<Foo<int>>` is
/// `ns::Tpl`, `Outer<int>::Inner` is `Outer::Inner`), then trimmed; a stray `>` is dropped too. A name with no `<`
/// comes back as it is, untrimmed.
pub fn strip_cpp_template_args(name: &str) -> String {
    if !name.contains('<') {
        return name.to_string();
    }
    let mut out = String::new();
    let mut depth = 0usize;
    for ch in name.chars() {
        match ch {
            '<' => depth += 1,
            '>' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(ch),
            _ => {}
        }
    }
    let units: Vec<u16> = out.encode_utf16().collect();
    String::from_utf16_lossy(js_trim_units(&units))
}
