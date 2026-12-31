// codechi:test zut
use super::include_walk_fixture::with_walk;
use crate::discover::ScanConfig;

#[test]
fn only_ignored_folders_beyond_include_reach_are_unclaimed() {
    let config = ScanConfig { include: vec!["gen/**/*.ts".into()], ..Default::default() };
    let mut scope = super::pruned_scope::PrunedScope::default();
    scope.named.extend(["gen/hidden/".into(), "other/hidden/".into()]);
    with_walk(config, scope, |walk| {
        for (rel, expected) in [("gen/hidden/", true), ("gen/open/", true), ("other/hidden/", false), ("other/open/", true)] {
            assert_eq!(walk.claim_folder(rel, &(rel.into(), 0)), expected, "{rel}");
        }
    });
}
