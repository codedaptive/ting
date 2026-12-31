use super::layer_reader::LayerReader;

impl LayerReader<'_> {
    pub(super) fn child_relative(rel: &str, name: &str) -> String {
        if rel.is_empty() { name.to_owned() } else { format!("{rel}/{name}") }
    }
}
