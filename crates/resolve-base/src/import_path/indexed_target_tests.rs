// codechi:test zit
//! `indexed_target`, `built_source_of` and `declared_workspace_entry`: only the index counts.

use super::built_source_of::built_source_of;
use super::declared_workspace_entry::declared_workspace_entry;
use super::indexed_target::indexed_target;
use super::test_fixture::project;
use crate::workspace_packages::WorkspaceImportTargets;
use ::shared::Language;

#[test]
fn a_target_as_written_with_suffixes_or_as_an_emitted_source_but_never_a_disk_only_file() {
    let mut ctx = project(&["p/a.ts", "p/b/index.ts", "p/c.ts"], &[]);
    ctx.add_disk_file("p/built.js", "");
    let ts = Language::Typescript;
    assert_eq!(
        indexed_target("p/a.ts", ts, &ctx).as_deref(),
        Some("p/a.ts")
    );
    assert_eq!(
        indexed_target("p/b", ts, &ctx).as_deref(),
        Some("p/b/index.ts")
    );
    assert_eq!(
        indexed_target("p/c.js", ts, &ctx).as_deref(),
        Some("p/c.ts")
    );
    assert_eq!(indexed_target("p/built.js", ts, &ctx), None);
}

#[test]
fn build_output_is_read_as_the_source_the_index_holds() {
    let ctx = project(&["pkg/src/index.ts", "pkg/src/node/index.ts"], &[]);
    let ts = Language::Typescript;
    assert_eq!(
        built_source_of("pkg/dist/index.js", "pkg", ts, &ctx).as_deref(),
        Some("pkg/src/index.ts")
    );
    assert_eq!(
        built_source_of("pkg/dist/node/index.js", "pkg", ts, &ctx).as_deref(),
        Some("pkg/src/node/index.ts")
    );
    assert_eq!(built_source_of("pkg/dist/bundle.js", "pkg", ts, &ctx), None);
}

#[test]
fn the_first_declared_target_the_index_holds_wins_built_or_not() {
    let ctx = project(&["pkg/src/index.ts", "pkg/src/browser.ts"], &[]);
    let targets = |declared: &[&str]| WorkspaceImportTargets {
        declared: declared.iter().map(|d| d.to_string()).collect(),
        directory: "pkg".into(),
        package_dir: "pkg".into(),
    };
    let ts = Language::Typescript;
    assert_eq!(
        declared_workspace_entry(
            &targets(&["pkg/dist/index.js", "pkg/src/browser.ts"]),
            ts,
            &ctx
        )
        .as_deref(),
        Some("pkg/src/index.ts")
    );
    assert_eq!(
        declared_workspace_entry(&targets(&["pkg/dist/bundle.js"]), ts, &ctx),
        None
    );
}
