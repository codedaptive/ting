// codechi:test rit
use super::resolve_astro_component::resolve_astro_component;
use ::resolve_base::test_support::{context_of, node};
use ::shared::{Language, NodeKind};

// Fork astro.ts:175-195; component-same-folder.test.ts:114-122.
#[test]
fn zut_prefers_first_component_in_referencing_folder() {
    let ctx = context_of(vec![
        node("sibling", NodeKind::Component, "Widget", "Widget", "src/ui-kit/Widget.astro", Language::Astro, 1),
        node("nested", NodeKind::Component, "Widget", "Widget", "src/ui/sub/Widget.astro", Language::Astro, 1),
        node("same", NodeKind::Component, "Widget", "Widget", "src/ui/Widget.astro", Language::Astro, 1),
    ]);
    assert_eq!(resolve_astro_component("Widget", "src/ui/Card.astro", &ctx).as_deref(), Some("nested"));
}

// Fork astro.ts:180-195; component-same-folder.test.ts:114-122.
#[test]
fn zut_only_unambiguous_outside_component_resolves() {
    let one = context_of(vec![
        node("function", NodeKind::Function, "Widget", "Widget", "src/ui/f.ts", Language::Typescript, 1),
        node("single", NodeKind::Component, "Widget", "Widget", "lib/Widget.astro", Language::Astro, 1),
    ]);
    assert_eq!(resolve_astro_component("Widget", "src/ui/Card.astro", &one).as_deref(), Some("single"));
    assert!(resolve_astro_component("Missing", "src/ui/Card.astro", &one).is_none());
    let two = context_of(vec![
        node("sibling", NodeKind::Component, "Widget", "Widget", "src/ui-kit/Widget.astro", Language::Astro, 1),
        node("other", NodeKind::Component, "Widget", "Widget", "lib/Widget.astro", Language::Astro, 1),
    ]);
    assert!(resolve_astro_component("Widget", "src/ui/Card.astro", &two).is_none());
    assert!(resolve_astro_component("Widget", "Card.astro", &two).is_none());
}
