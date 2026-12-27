use std::path::Path;

use super::{include_walk::IncludeWalk, pruned_scope::PrunedScope};
use crate::discover::{defaults_only_ignore, optional_rules, ScanConfig, ScanSkipStats};
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};

pub(super) fn with_walk(config: ScanConfig, scope: PrunedScope, check: impl FnOnce(&mut IncludeWalk<'_>)) {
    with_walk_lending_stats(config, scope, None, check);
}

pub(super) fn with_walk_lending_stats(
    config: ScanConfig,
    scope: PrunedScope,
    stats: Option<&mut ScanSkipStats>,
    check: impl FnOnce(&mut IncludeWalk<'_>),
) {
    let root = Path::new("/nonexistent-tessera-include-walk/root");
    let fixture = FileSourceFixture {
        files: ["gen/sub/x.ts", "gen/.git/x.ts", "gen/.ccting/x.ts"]
            .map(|name| (name.into(), vec![])).into(),
        links: vec![("gen/alias".into(), "sub".into()), ("gen/link.ts".into(), "pipe.ts".into())],
        others: vec!["gen/pipe.ts".into()],
        dirs: vec![],
        unnamed: vec![],
        unnamed_links: vec![],
    };
    check(&mut IncludeWalk {
        files: &MemoryFileSource::from_fixture(root, &fixture, None, true),
        root,
        config: &config,
        scope: &scope,
        stats,
        unnamed_held: &mut Default::default(),
        held: &mut Default::default(),
        include: optional_rules(&config.include).unwrap(),
        exclude: optional_rules(&config.exclude),
        defaults: defaults_only_ignore(),
        visited: Default::default(),
        seen: Default::default(),
        out: vec![],
    });
}
