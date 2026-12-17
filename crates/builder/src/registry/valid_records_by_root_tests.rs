// codechi:test zit
//! Tests of `valid_records_by_root`: which record texts it keeps, and their order, without the disk.

use super::valid_records_by_root::valid_records_by_root;
use super::RegisteredProject;

fn texts(items: &[&str]) -> Vec<String> {
    items.iter().map(|t| (*t).to_owned()).collect()
}

#[test]
fn zut_invalid_texts_are_dropped() {
    let records = valid_records_by_root(texts(&[
        "{",
        r#"{"root":"/bad-nonce","commonDir":null,"flags":0,"registeredAt":"x","seedNonce":42}"#,
        r#"{"root":"/missing-common","flags":0,"registeredAt":"x"}"#,
        r#"{"root":5,"commonDir":null,"flags":0,"registeredAt":"x"}"#,
    ]));
    assert_eq!(records, Vec::<RegisteredProject>::new());
}

#[test]
fn zut_valid_records_come_back_sorted_by_root() {
    let records = valid_records_by_root(texts(&[
        r#"{"root":"/zeta","commonDir":null,"flags":2,"registeredAt":"2001-02-03T04:05:06Z"}"#,
        "{",
        r#"{"root":"/alpha","commonDir":"/repo.git","flags":1,"registeredAt":"x","seedNonce":"n"}"#,
        r#"{"root":"/mid","commonDir":null,"flags":0,"registeredAt":"y"}"#,
    ]));
    assert_eq!(
        records,
        vec![
            RegisteredProject {
                root: "/alpha".into(),
                common_dir: Some("/repo.git".into()),
                flags: 1,
                registered_at: "x".into(),
                seed_nonce: Some("n".into()),
            },
            RegisteredProject {
                root: "/mid".into(),
                common_dir: None,
                flags: 0,
                registered_at: "y".into(),
                seed_nonce: None,
            },
            RegisteredProject {
                root: "/zeta".into(),
                common_dir: None,
                flags: 2,
                registered_at: "2001-02-03T04:05:06Z".into(),
                seed_nonce: None,
            },
        ]
    );
}

#[test]
fn zut_no_texts_list_nothing() {
    assert_eq!(valid_records_by_root(Vec::new()), Vec::<RegisteredProject>::new());
}
