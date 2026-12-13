use crate::done::vcs::owning_lane;

fn zut_owning_lane() {
    for (path, want) in [
        ("crates/shared/src/git/git_root_by_stat.rs", "store"),
        ("crates/source-files/src/discover/walk/scan_directory_walk.rs", "extract"),
        ("crates/kernel/src/a.rs", "extract"),
        ("crates/resolve-base/src/a.rs", "resolve"),
        ("crates/vcs/src/lib.rs", "sync"),
        ("crates/builder/src/seed/is_abandoned_index.rs", "sync"),
        ("crates/tool-support/src/folder/is_outside_folder.rs", "tools"),
        ("crates/cli/src/main.rs", "server"),
        ("crates/cli-index/build.rs", "server"),
        ("crates/tessera/tests/sync/a.rs", "sync"),
        ("crates/tessera/tests/cli/a.rs", "server"),
        ("crates/tessera/tests/parity/done/vcs/site.rs", "parity"),
        ("crates/tessera-parity/tests/parity/done/vcs/site.rs", "parity"),
        ("crates/tessera/tests/validation/store/a.rs", "store"),
        ("crates/tessera/tests/validation/extract/a.rs", "extract"),
        ("crates/tessera/tests/validation/main.rs", "server"),
        ("crates/tessera/tests/validation/parity/a.rs", "server"),
        ("crates/tessera/tests/store/a.rs", "server"),
        ("crates/tessera/src/main.rs", "server"),
        ("crates/kernel-grammars/src/a.rs", "orchestrator"),
        ("crates/brand-new/src/a.rs", "orchestrator"),
        ("Cargo.toml", "orchestrator"),
    ] {
        assert_eq!(owning_lane(path), want, "{path}");
    }
}

case_table! {
    zut_owning_lane,
}
