//! `CPP_COMPILE_DB_FILES`: where a project's Clang compilation database can be.

/// The Clang compilation databases a project can have, from its root; the first one on disk is the one read (fork
/// `CPP_COMPILE_DB_FILES`, import-resolver.ts:1718-1724).
pub const CPP_COMPILE_DB_FILES: [&str; 5] = [
    "compile_commands.json",
    "build/compile_commands.json",
    "cmake-build-debug/compile_commands.json",
    "cmake-build-release/compile_commands.json",
    "out/compile_commands.json",
];
