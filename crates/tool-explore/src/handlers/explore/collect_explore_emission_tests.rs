// codechi:test rit
use super::{
    collect_explore_emission::collect_explore_emission,
    explore_test_fixture::{project, section},
};
use crate::explore::session::ExploreLineRange;
fn text(s: &super::rendering::FileSection) -> String {
    format!("{}\n\n```{}\n{}\n```", s.header, s.language, s.body)
}
#[test]
fn rit_only_exact_source_in_a_surviving_fence_enters_history() {
    let fixture = project();
    let project = fixture.open();
    let s = section();
    let answer =
        collect_explore_emission(&project, &::tool_support::folder::sparse_top_of(&::shared::git::default_vcs(), fixture.root()), "alphaFlow", &[section()], &text(&s), true).unwrap();
    assert_eq!(
        answer.files[0].ranges,
        [ExploreLineRange { start: 1, end: 1 }]
    );
    assert_eq!(
        answer.source_bytes,
        u64::try_from(::search::search::js_length(&s.body)).unwrap()
    );
    let dropped =
        collect_explore_emission(&project, &::tool_support::folder::sparse_top_of(&::shared::git::default_vcs(), fixture.root()), "alphaFlow", &[section()], "only a pointer", true)
            .unwrap();
    assert!(dropped.files.is_empty());
    assert_eq!(dropped.source_bytes, 0);
}
#[test]
fn rit_a_pointer_or_a_synthesized_signature_cannot_claim_source() {
    let fixture = project();
    let project = fixture.open();
    let mut s = section();
    s.body = "1\tfunction alphaFlow()".into();
    s.covered = vec![ExploreLineRange { start: 1, end: 5 }];
    let rendered = text(&s);
    let answer = collect_explore_emission(&project, &::tool_support::folder::sparse_top_of(&::shared::git::default_vcs(), fixture.root()), "alphaFlow", &[s], &rendered, true).unwrap();
    assert!(answer.files.is_empty());
    assert_eq!(answer.source_bytes, 0);
}
#[test]
fn rit_a_fingerprint_that_no_longer_matches_is_not_evidence() {
    let fixture = project();
    let project = fixture.open();
    let s = section();
    let rendered = text(&s);
    std::fs::write(fixture.root().join("src/a.ts"), "changed").unwrap();
    assert!(
        collect_explore_emission(&project, &::tool_support::folder::sparse_top_of(&::shared::git::default_vcs(), fixture.root()), "alphaFlow", &[s], &rendered, true)
            .unwrap()
            .files
            .is_empty()
    );
}
