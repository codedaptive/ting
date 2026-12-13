use crate::verdict_judgement::VerdictJudgement;

fn not_run_equality_compares_the_reason() {
    assert_eq!(VerdictJudgement::NotRun("a".into()), VerdictJudgement::NotRun("a".into()));
    assert_ne!(VerdictJudgement::NotRun("a".into()), VerdictJudgement::NotRun("b".into()));
}

fn different_equality_compares_both_ordered_fields() {
    let judgement = VerdictJudgement::Different { golden: "yes".into(), side: "no".into() };
    assert_eq!(judgement, VerdictJudgement::Different { golden: "yes".into(), side: "no".into() });
    assert_ne!(judgement, VerdictJudgement::Different { golden: "no".into(), side: "no".into() });
    assert_ne!(judgement, VerdictJudgement::Different { golden: "yes".into(), side: "yes".into() });
    assert_ne!(judgement, VerdictJudgement::Different { golden: "no".into(), side: "yes".into() });
}

fn variants_are_pairwise_distinct() {
    let variants = [
        VerdictJudgement::Equal,
        VerdictJudgement::Different { golden: "yes".into(), side: "no".into() },
        VerdictJudgement::NotRun("a".into()),
        VerdictJudgement::Missing,
    ];
    for (i, left) in variants.iter().enumerate() {
        for right in &variants[i + 1..] {
            assert_ne!(left, right);
            assert_ne!(right, left);
        }
    }
}

fn clone_preserves_each_variant_and_its_fields() {
    let variants = [
        VerdictJudgement::Equal,
        VerdictJudgement::Different { golden: "yes".into(), side: "no".into() },
        VerdictJudgement::NotRun("a".into()),
        VerdictJudgement::Missing,
    ];
    for value in variants {
        assert_eq!(value.clone(), value);
    }
}

fn debug_names_each_variant() {
    for (value, name) in [
        (VerdictJudgement::Equal, "Equal"),
        (VerdictJudgement::Different { golden: "yes".into(), side: "no".into() }, "Different"),
        (VerdictJudgement::NotRun("a".into()), "NotRun"),
        (VerdictJudgement::Missing, "Missing"),
    ] {
        assert!(format!("{value:?}").starts_with(name));
    }
}

case_table! {
    not_run_equality_compares_the_reason,
    different_equality_compares_both_ordered_fields,
    variants_are_pairwise_distinct,
    clone_preserves_each_variant_and_its_fields,
    debug_names_each_variant,
}
