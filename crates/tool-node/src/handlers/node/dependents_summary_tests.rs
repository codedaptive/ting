// codechi:test zut
use super::dependents_summary::dependents_summary;

#[test]
fn names_up_to_eight_dependents() {
    assert_eq!(
        dependents_summary(&[]),
        "no other indexed file depends on it"
    );
    assert_eq!(
        dependents_summary(&["src/main.rs".into()]),
        "used by 1 file: src/main.rs"
    );
    let many: Vec<String> = (0..10).map(|i| format!("f{i}.rs")).collect();
    assert_eq!(
        dependents_summary(&many),
        "used by 10 files: f0.rs, f1.rs, f2.rs, f3.rs, f4.rs, f5.rs, f6.rs, f7.rs, +2 more"
    );
}
