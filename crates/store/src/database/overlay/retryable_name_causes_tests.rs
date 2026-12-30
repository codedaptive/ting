// codechi:test zut
use super::retryable_candidate::RetryableCandidate;
use super::retryable_name_causes::retryable_name_causes;
use crate::database::test_store::reference;
use crate::layer_file::OverrideCause;
use crate::{HideCauses, ReferenceKey};

fn key(name: &str) -> ReferenceKey {
    ReferenceKey::from(&reference("s", name, "s.ts"))
}

fn candidate(row_id: i64, name: &str, matched: &[&str]) -> RetryableCandidate {
    RetryableCandidate {
        row_id,
        key: key(name),
        name_tail: "tail".into(),
        member_tail: "member".into(),
        module_parked: true,
        matched: matched.iter().map(|&name| name.to_owned()).collect(),
    }
}

#[test]
fn zut_each_key_carries_every_name_its_candidates_matched() {
    for (case, candidates, expected) in [
        ("one name", vec![candidate(1, "util.get", &["get"])], vec![("util.get", vec!["get"])]),
        (
            "one key unions its candidates",
            vec![candidate(5, "util.get", &["get"]), candidate(6, "util.get", &["module:m", "util"])],
            vec![("util.get", vec!["get", "module:m", "util"])],
        ),
        (
            "two keys keep their own",
            vec![candidate(1, "a.hot", &["hot"]), candidate(2, "a.rare", &["rare"])],
            vec![("a.hot", vec!["hot"]), ("a.rare", vec!["rare"])],
        ),
        ("no matched names", vec![candidate(1, "util.get", &[])], vec![]),
        ("no candidates", vec![], vec![]),
    ] {
        let expected: HideCauses<ReferenceKey> = expected
            .into_iter()
            .map(|(name, causes)| (key(name), causes.into_iter().map(|cause| OverrideCause::Name(cause.into())).collect()))
            .collect();
        assert_eq!(retryable_name_causes(&candidates), expected, "{case}");
    }
}
