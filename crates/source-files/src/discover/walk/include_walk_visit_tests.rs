// codechi:test zut
use super::include_walk_fixture::with_walk;
use crate::discover::ScanConfig;

#[test]
fn visit_filters_files_deduplicates_and_descends() {
    let config = ScanConfig {
        include: vec!["gen/".into(), "node_modules/".into()],
        exclude: vec!["gen/drop.ts".into()],
        ..Default::default()
    };
    with_walk(config, Default::default(), |walk| {
        for (rel, is_dir, expected) in [
            ("gen/drop.ts", false, vec![]),
            ("node_modules/x.ts", false, vec![]),
            ("other/x.ts", false, vec![]),
            ("gen/x.bin", false, vec![]),
            ("gen/keep.ts", false, vec!["gen/keep.ts"]),
            ("gen/sub", true, vec!["gen/sub/x.ts"]),
        ] {
            for _ in 0..2 {
                walk.visit(&walk.root.join(rel), is_dir, None);
            }
            assert_eq!(walk.out, expected, "{rel}");
            walk.out.clear();
        }
    });
}
