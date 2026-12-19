// codechi:test rit
//! Real-index orphans completeness: unresolved references counted once across guessed entries, with distinct
//! first-seen names, and dynamic dispatch reachability from Java and Rust method metadata.
use crate::blast_repo::BlastRepo;
use ::tool_orphans::handlers::orphans::handle_orphans;
use serde_json::{json, Value};

/// The resolver leaves these three `is_match` calls unresolved, whether or not the missing impl exists.
const STRATEGY: &str = r#"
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
            Literal(ref s) => s.is_match(x),
            Prefix(ref s) => s.is_match(x),
            Suffix(ref s) => s.is_match(x),
        }
    }
"#;

/// The same shape with `is_ready`, so a second guessed entry carries its own three unresolved references.
const PLAN: &str = r#"
    pub enum Plan { Literal(LiteralPlan), Prefix(PrefixPlan), Suffix(SuffixPlan) }
    use self::Plan::*;
    pub struct LiteralPlan;
    pub struct PrefixPlan;
    impl PrefixPlan { pub fn is_ready(&self, x: &str) -> bool { x.len() > 1 } }
    pub struct SuffixPlan;
    impl SuffixPlan { pub fn is_ready(&self, x: &str) -> bool { x.len() > 2 } }
    pub fn ready(plan: &Plan, x: &str) -> bool {
        match *plan {
            Literal(ref s) => s.is_ready(x),
            Prefix(ref s) => s.is_ready(x),
            Suffix(ref s) => s.is_ready(x),
        }
    }
"#;

macro_rules! type_use_orphans_rows {
    ($($name:ident: $metadata:expr => $guessed:expr),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            let repo = BlastRepo::new("type-use-orphans");
            repo.write("src/caller.rs", "pub fn runner() {}\n");
            repo.commit("base");
            repo.git(&["tag", "base"]);
            repo.write("src/target.rs", "pub fn target() {}\n");
            repo.commit("add target");
            repo.index();
            crate::tool_edge_marks::write_type_use(&repo.root, "runner", "target", $metadata);
            let result = handle_orphans(&repo.project(), json!({"base":"base", "format":"json"}).as_object().unwrap(), None);
            let answer: Value = serde_json::from_str(&result.content[0].text).unwrap();
            let guessed = answer["guessed"].as_array().unwrap().iter().find(|entry| entry["name"] == "target");
            assert_eq!(guessed.is_some(), $guessed, "{answer}");
            assert!(!answer["orphans"].as_array().unwrap().iter().any(|entry| entry["name"] == "target"), "{answer}");
            let reasons = answer["completeness"]["reasons"].as_array().unwrap();
            assert_eq!(reasons.iter().filter(|reason| reason["kind"] == "name-only").count(), usize::from($guessed), "{answer}");
            if $guessed {
                assert_eq!(reasons.iter().find(|reason| reason["kind"] == "name-only").unwrap()["detail"], "1 edge bound by name only");
            }
        }
    )+};
}

type_use_orphans_rows!(
    zit_type_use_orphans_fuzzy: json!({"resolvedBy":"fuzzy", "confidence":0.5, "typeQualified":true}) => true,
    zit_type_use_orphans_plain: json!({"resolvedBy":"exact-match", "confidence":0.95}) => false,
);

#[test]
fn zit_orphans_unresolved_reason_counts_each_reference_once_and_lists_names_once() {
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

#[test]
fn zit_orphans_unresolved_reason_counts_overlapping_reference_sets() {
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

#[test]
fn zit_orphans_dynamic_reason_uses_indexed_method_metadata_and_owners() {
    let repo = BlastRepo::new("orphans-completeness-dispatch");
    repo.write("src/Api.java", "interface Api {\n}\n");
    repo.write("src/Worker.java", "class Worker {\n}\n");
    repo.write("src/dispatch.rs", "pub trait Dispatch {\n}\npub struct Widget;\n");
    repo.commit("base");
    repo.git(&["tag", "base"]);
    repo.write("src/Api.java", "interface Api {\n    private void interfacePrivate() {}\n}\n");
    repo.write("src/Worker.java", "class Worker {\n    private void classPrivate() {}\n    public static void classStatic() {}\n    public void classInstance() {}\n}\n");
    repo.write("src/dispatch.rs", "pub trait Dispatch {\n    fn trait_method(&self);\n}\npub struct Widget;\nimpl Widget {\n    pub fn inherent_method(&self) {}\n}\n");
    repo.commit("add methods");
    repo.index();
    let args = json!({"base": "base", "format": "json"});
    let result = handle_orphans(&repo.project(), args.as_object().unwrap(), None);
    assert!(!result.is_error, "{:?}", result.content);
    let answer: Value = serde_json::from_str(&result.content[0].text).unwrap();
    let mut names: Vec<_> = answer["orphans"].as_array().unwrap().iter()
        .chain(answer["guessed"].as_array().unwrap())
        .filter(|entry| entry["kind"] == "method")
        .map(|entry| entry["name"].as_str().unwrap())
        .collect();
    names.sort();
    assert_eq!(names, ["classInstance", "classPrivate", "classStatic", "inherent_method", "interfacePrivate", "trait_method"], "{answer}");
    assert_eq!(
        answer["completeness"],
        json!({"complete": false, "reasons": [{"kind": "dynamic", "detail": "dynamic dispatch can reach interfacePrivate, classInstance, trait_method"}]}),
        "{answer}"
    );
}
