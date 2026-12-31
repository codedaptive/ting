// codechi:test zut
use super::cpp_compile_db_files::CPP_COMPILE_DB_FILES;

#[test]
fn zut_compile_database_paths_follow_fork_priority_order() {
    // Fork import-resolver.ts:1718-1724 at 4fdda779; the first path on disk is read.
    assert_eq!(
        CPP_COMPILE_DB_FILES,
        [
            "compile_commands.json",
            "build/compile_commands.json",
            "cmake-build-debug/compile_commands.json",
            "cmake-build-release/compile_commands.json",
            "out/compile_commands.json",
        ]
    );
}
