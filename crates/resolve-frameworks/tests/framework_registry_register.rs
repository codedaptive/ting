mod support;
use support::Stub;
use resolve_frameworks::{FrameworkRegistry};
use ::shared_model::Language;
use std::sync::Arc;

fn names(registry: &FrameworkRegistry) -> Vec<String> {
    registry
        .all()
        .iter()
        .map(|framework| framework.name().to_string())
        .collect()
}

#[test]
fn register_replaces_a_resolver_of_the_same_name_by_removing_it_then_appending() {
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(Stub {
        name: "swiftui",
        languages: Some(vec![Language::Rust]),
        ..Default::default()
    }));
    assert_eq!(
        names(&registry),
        [
            "express",
            "svelte",
            "sveltekit-router",
            "vue-router",
            "astro",
            "spring",
            "go",
            "rust",
            "aspnet",
            "uikit",
            "vapor",
            "swift-objc-bridge",
            "cics",
            "terraform",
            "swiftui"
        ]
    );
    let replacement = registry.get("swiftui").expect("the replacement");
    assert_eq!(replacement.languages(), Some(&[Language::Rust][..]));
}
