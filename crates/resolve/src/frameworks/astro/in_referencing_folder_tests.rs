// codechi:test rit
use super::in_referencing_folder::in_referencing_folder;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

// Fork component-folder.ts:1-26; component-same-folder.test.ts:114-122.
#[test]
fn zut_folder_boundary_descendants_and_order() {
    let candidates = vec![
        node("sibling", NodeKind::Component, "Widget", "Widget", "src/ui-kit/Widget.astro", Language::Astro, 1),
        node("nested", NodeKind::Component, "Widget", "Widget", "src/ui/sub/Widget.astro", Language::Astro, 1),
        node("same", NodeKind::Component, "Widget", "Widget", "src/ui/Widget.astro", Language::Astro, 1),
    ];
    let result = in_referencing_folder("src/ui/Card.astro", &candidates);
    assert_eq!(result.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), ["nested", "same"]);
}

// Fork component-folder.ts:14-26.
#[test]
fn zut_root_file_has_no_preferred_folder() {
    let candidates = vec![node("x", NodeKind::Component, "Widget", "Widget", "Widget.astro", Language::Astro, 1)];
    assert!(in_referencing_folder("Card.astro", &candidates).is_empty());
}
