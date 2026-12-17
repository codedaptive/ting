// codechi:test zut
//! Import context is public data, retaining an absent versus empty module specifier.

use ::shared::Language;
use crate::ImportInto;

#[test]
fn resurrect_imports_context_keeps_empty_and_absent_specifiers_distinct() {
    let absent = ImportInto {
        file_path: "s.ts".into(),
        language: Language::Typescript,
        ref_name: None,
    };
    let empty = ImportInto {
        ref_name: Some(String::new()),
        ..absent.clone()
    };
    assert_ne!(empty, absent);
    assert_eq!(empty.ref_name.as_deref(), Some(""));
}
