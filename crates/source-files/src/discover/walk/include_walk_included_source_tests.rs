// codechi:test zut
use super::unnamed_match::UnnamedMatch;
use super::include_walk_fixture::with_walk;
use crate::discover::ScanConfig;

#[test]
fn inclusion_requires_a_source_classification() {
    let config = ScanConfig { include: vec!["gen/".into()], ..Default::default() };
    with_walk(config, Default::default(), |walk| {
        let unnamed = UnnamedMatch {
            path: walk.root.join("gen/x.ts"),
            raw: None,
            kind: ::shared::EntryKind::Symlink,
            classification: None,
            key: ("gen/".into(), 0),
        };
        for (rel, item, expected) in [
            ("gen/x.ts", None, true),
            ("gen/x.bin", None, false),
            ("other/x.ts", None, false),
            ("gen/x.ts", Some(&unnamed), false),
        ] {
            assert_eq!(walk.included_source(rel, item), expected, "{rel} unnamed={}", item.is_some());
        }
    });
}
