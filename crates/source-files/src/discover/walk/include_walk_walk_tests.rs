// codechi:test zut
use super::include_walk_fixture::with_walk;
use crate::discover::ScanConfig;

#[test]
fn walk_lists_special_files_but_skips_metadata_and_revisited_folders() {
    let config = ScanConfig { include: vec!["gen/".into()], ..Default::default() };
    with_walk(config, Default::default(), |walk| {
        for (dir, expected) in [
            ("gen/sub", vec!["gen/sub/x.ts"]),
            ("gen/alias", vec![]),
            ("gen", vec!["gen/link.ts", "gen/pipe.ts"]),
        ] {
            walk.walk(&walk.root.join(dir));
            walk.out.sort();
            assert_eq!(walk.out, expected, "{dir}");
            walk.out.clear();
        }
    });
}
