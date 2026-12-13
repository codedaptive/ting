use crate::done::vcs::lane_note;

fn zut_lane_note() {
    let unlisted = |c: &str, lane: &str| Some(format!("product.md lists no lane for crates/{c}; the zone guard places it with {lane}"));
    let listed = |c: &str, lane: &str| {
        Some(format!("product.md lists crates/{c} with the orchestrator; the zone guard places it with {lane}"))
    };
    for (path, want) in [
        ("crates/vcs/src/lib.rs", unlisted("vcs", "sync")),
        ("crates/fts-tokens/src/a.rs", unlisted("fts-tokens", "store")),
        ("crates/name-segments/src/a.rs", unlisted("name-segments", "store")),
        ("crates/shared/src/git/git_root_by_stat.rs", listed("shared", "store")),
        ("crates/kernel/src/a.rs", listed("kernel", "extract")),
        ("crates/cli/src/main.rs", listed("cli", "server")),
        ("crates/cli-index/src/a.rs", None),
        ("crates/repo-state/src/worktree/locate_repository.rs", None),
        ("crates/vcs-extra/src/a.rs", None),
        ("vcs/src/a.rs", None),
        ("Cargo.toml", None),
    ] {
        assert_eq!(lane_note(path), want, "{path}");
    }
}

case_table! {
    zut_lane_note,
}
