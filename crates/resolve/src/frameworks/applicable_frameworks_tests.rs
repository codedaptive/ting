// codechi:test zit
use super::{applicable_frameworks, test_support::Stub, FrameworkResolver};
use ::shared::Language;
use std::sync::Arc;

#[test]
fn omitted_languages_are_universal_but_an_empty_list_is_not() {
    let items: Vec<Arc<dyn FrameworkResolver>> = vec![
        Arc::new(Stub::default()),
        Arc::new(Stub {
            languages: Some(vec![]),
            ..Default::default()
        }),
    ];
    let applicable = applicable_frameworks(&items, Language::Swift);
    assert_eq!(applicable.len(), 1);
    assert!(Arc::ptr_eq(&applicable[0], &items[0]));
}
