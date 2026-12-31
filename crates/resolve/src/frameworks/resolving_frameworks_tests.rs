// codechi:test zit
use super::{resolving_frameworks, test_support::Stub, FrameworkResolver};
use ::shared::Language;
use std::sync::Arc;

#[test]
fn resolve_languages_precedes_languages_including_an_empty_override() {
    let items: Vec<Arc<dyn FrameworkResolver>> = vec![
        Arc::new(Stub {
            name: "override",
            languages: Some(vec![Language::Swift]),
            resolving: Some(vec![Language::Rust]),
            ..Default::default()
        }),
        Arc::new(Stub {
            name: "empty",
            languages: Some(vec![Language::Rust]),
            resolving: Some(vec![]),
            ..Default::default()
        }),
    ];
    assert!(resolving_frameworks(&items, Language::Swift).is_empty());
    assert_eq!(
        resolving_frameworks(&items, Language::Rust)
            .iter()
            .map(|framework| framework.name())
            .collect::<Vec<_>>(),
        ["override"]
    );
}
