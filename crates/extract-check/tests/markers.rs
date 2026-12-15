use extract_check::{parse_check, ParseCheckAnswer, UnsupportedReason};
use shared_model::Language;
use source_memory::MemorySource;
use std::collections::HashMap;
use std::path::Path;

#[test]
fn theme_markers_use_the_supplied_source() {
    let root = Path::new("shop");
    let mut source = MemorySource::default();
    let overrides = HashMap::from([(".json".to_string(), Language::Python)]);
    let check = |tree: &MemorySource| {
        parse_check("templates/item.json", "{}", Some(&overrides), Some((root, tree)))
    };
    assert_eq!(check(&source), ParseCheckAnswer::Parses);
    source.insert(root.join("layout/theme.liquid"), "", 0);
    assert_eq!(check(&source), ParseCheckAnswer::Unsupported(UnsupportedReason::SeveralTrees));
}
