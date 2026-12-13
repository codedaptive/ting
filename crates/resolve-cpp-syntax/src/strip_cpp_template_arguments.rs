//! `strip_cpp_template_arguments`: C++ text without its template argument lists.

/// `text` with every `<…>` and what it holds removed (fork `stripCppTemplateArguments`, cpp-type-aliases.ts:75-84):
/// `SkipList::Iterator` for `SkipList<const char*, Cmp<int>>::Iterator`. A `>` with no open `<` is dropped.
pub fn strip_cpp_template_arguments(text: &str) -> String {
    let mut depth = 0usize;
    text.chars()
        .filter(|&c| match c {
            '<' => {
                depth += 1;
                false
            }
            '>' => {
                depth = depth.saturating_sub(1);
                false
            }
            _ => depth == 0,
        })
        .collect()
}
