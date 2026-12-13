use super::*;

pub(super) fn zit_orphans_unresolved_reason_counts_each_reference_once_and_lists_names_once() {
    let repo = BlastRepo::new("orphans-completeness-two-unresolved");
    repo.write("src/strategy.rs", STRATEGY);
    repo.write("src/plan.rs", PLAN);
    repo.commit("base");
    repo.git(&["tag", "base"]);
    repo.write("src/extra.rs", "impl LiteralStrategy { pub fn is_match(&self, x: &str) -> bool { x.is_empty() } }\n");
    repo.write("src/extra_match.rs", "impl OtherStrategy { pub fn is_match(&self, x: &str) -> bool { x.is_empty() } }\n");
    repo.write("src/extra_plan.rs", "impl LiteralPlan { pub fn is_ready(&self, x: &str) -> bool { x.is_empty() } }\n");
    repo.commit("add symbols");
    repo.index();
    let args = json!({"base": "base", "format": "json"});
    let result = handle_orphans(&repo.project(), args.as_object().unwrap(), None);
    assert!(!result.is_error, "{:?}", result.content);
    let answer: Value = serde_json::from_str(&result.content[0].text).unwrap();
    let guessed: Vec<_> = answer["guessed"].as_array().unwrap().iter()
        .map(|entry| (&entry["name"], &entry["unresolvedCount"]))
        .collect();
    assert_eq!(guessed, vec![(&json!("is_match"), &json!(3)), (&json!("is_match"), &json!(3)), (&json!("is_ready"), &json!(3))], "{answer}");
    assert_eq!(
        answer["completeness"],
        json!({"complete": false, "reasons": [{"kind": "unresolved", "detail": "6 unresolved references named is_match, is_ready"}]}),
        "{answer}"
    );
}

pub(super) fn zit_orphans_unresolved_reason_counts_overlapping_reference_sets() {
    let repo = BlastRepo::new("orphans-completeness-overlap");
    repo.write("src/strategy.rs", r#"
        pub enum Strategy { Literal(LiteralStrategy), Prefix(PrefixStrategy), Suffix(SuffixStrategy) }
        use self::Strategy::*;
        pub struct LiteralStrategy;
        pub struct OtherStrategy;
        pub struct PrefixStrategy;
        impl PrefixStrategy { pub fn is_match(&self, x: &str) -> bool { x.len() > 1 } }
        pub struct SuffixStrategy;
        impl SuffixStrategy { pub fn is_match(&self, x: &str) -> bool { x.len() > 2 } }
        pub fn matches(strategy: &Strategy, x: &str) -> bool {
            match *strategy {
                Prefix(ref s) => s.is_match(x),
                _ => false,
            }
        }
    "#);
    repo.commit("base");
    repo.git(&["tag", "base"]);
    repo.write("src/extra.rs", r#"
        use crate::strategy::{LiteralStrategy, Strategy};
        use crate::strategy::Strategy::*;
        impl LiteralStrategy {
            pub fn is_match(&self, strategy: &Strategy, x: &str) -> bool {
                match *strategy {
                    Prefix(ref s) => s.is_match(x),
                    _ => false,
                }
            }
        }
    "#);
    repo.write("src/extra_match.rs", r#"
        use crate::strategy::{OtherStrategy, Strategy};
        use crate::strategy::Strategy::*;
        impl OtherStrategy {
            pub fn is_match(&self, strategy: &Strategy, x: &str) -> bool {
                match *strategy {
                    Prefix(ref s) => s.is_match(x),
                    _ => false,
                }
            }
        }
    "#);
    repo.commit("add symbols");
    repo.index();
    let args = json!({"base": "base", "format": "json"});
    let result = handle_orphans(&repo.project(), args.as_object().unwrap(), None);
    assert!(!result.is_error, "{:?}", result.content);
    let answer: Value = serde_json::from_str(&result.content[0].text).unwrap();
    let guessed: Vec<_> = answer["guessed"].as_array().unwrap().iter()
        .map(|entry| (&entry["name"], &entry["unresolvedCount"]))
        .collect();
    assert_eq!(guessed, vec![(&json!("is_match"), &json!(2)), (&json!("is_match"), &json!(2))], "{answer}");
    assert_eq!(answer["completeness"], json!({"complete": false, "reasons": [{"kind": "unresolved", "detail": "3 unresolved references named is_match"}]}), "{answer}");
}
