//! `kebab_to_pascal`: the fork's `kebabToPascal` (`src/extraction/vue-extractor.ts`).

/// `my-component` as `MyComponent`: each `-`-separated part with its first letter upper-cased (ASCII), empty parts
/// dropped. Vue allows either form for a component in a template.
pub(crate) fn kebab_to_pascal(name: &str) -> String {
    name.split('-')
        .map(|part| {
            let mut chars = part.chars();
            chars.next().map_or_else(String::new, |first| first.to_ascii_uppercase().to_string() + chars.as_str())
        })
        .collect()
}
