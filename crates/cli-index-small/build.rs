// Build script: records the commit this binary was built from, for `version`, and has cargo rebuild when HEAD moves.
// It reads version control only through ccvcslib (MISSION Done 9, docs/MISSION-tessera-2026-10-30.md:118; spec rule
// 19, docs/SPEC-ting-server.md), which names the files to watch.

use std::path::PathBuf;

use ccvcslib::Vcs;

/// The variable a release build outside git sets to name its commit.
const COMMIT_ENV: &str = "TESSERA_BUILD_COMMIT";

fn main() {
    let dir = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap_or_default());
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed={COMMIT_ENV}");
    let vcs = ccvcslib::GitVcs::default();
    let head = vcs.revision(&dir).ok();
    for line in cli_index_stamp::head_watch_lines(
        &dir,
        |dir| vcs.working_copy_root(dir),
        |root| vcs.head_watch_paths(root),
    ) {
        println!("{line}");
    }
    let commit = cli_index_stamp::build_commit(
        std::env::var(COMMIT_ENV).ok().as_deref(),
        head.as_ref().map(|head| head.0.as_str()),
    );
    println!("cargo:rustc-env={COMMIT_ENV}={commit}");
}
