// codechi:test zut
use super::include_walk_fixture::with_walk;
use crate::discover::ScanConfig;

#[test]
fn only_matching_excludes_block_a_path() {
    for (exclude, expected) in [(vec![], false), (vec!["gen/".into()], true), (vec!["other/".into()], false)] {
        let config = ScanConfig { include: vec!["gen/".into()], exclude, ..Default::default() };
        with_walk(config, Default::default(), |walk| {
            assert_eq!(walk.excluded("gen/x.ts"), expected, "{:?}", walk.config.exclude);
        });
    }
}
