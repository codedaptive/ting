//! `ProjectConfig::cpp_include_dirs`: where a C or C++ `#include` is searched for (fork `getCppIncludeDirs`, index.ts:
//! 1281-1283).

use std::collections::BTreeSet;

use super::cpp_compile_db_files::CPP_COMPILE_DB_FILES;
use super::project_config::ProjectConfig;
use super::read_compile_db_include_dirs::read_compile_db_include_dirs;
use resolve_base_model::context::ResolutionContext;

/// Root directories searched by name alone, compared lowercased (import-resolver.ts:1831,1839).
const CONVENTION_DIRS: [&str; 5] = ["include", "src", "lib", "api", "inc"];

/// The header extensions that make a root directory an include directory (import-resolver.ts:1846).
const HEADER_EXTENSIONS: [&str; 4] = [".h", ".hpp", ".hxx", ".hh"];

/// The first compilation database's include directories (fork `loadCppIncludeDirsFromCompileDB`, import-resolver.ts:
/// 1732-1738). `None` with no root on disk, no database, or one that cannot be read or parsed.
fn compile_db_include_dirs(ctx: &dyn ResolutionContext) -> Option<Vec<String>> {
    let root = ctx.project_root()?;
    let db = CPP_COMPILE_DB_FILES.iter().find(|file| ctx.file_exists(file))?;
    read_compile_db_include_dirs(&ctx.read_file(db)?, &root)
}

/// The root directories laid out as include directories (fork `loadCppIncludeDirsHeuristic`, import-resolver.ts:
/// 1829-1858), in sorted order: a conventional name, or a header file directly inside. The fork lists each directory
/// on disk for headers; this reads the indexed files instead, so a header the index skips does not count.
fn layout_include_dirs(ctx: &dyn ResolutionContext) -> Vec<String> {
    let with_headers: BTreeSet<String> = ctx
        .get_all_files()
        .iter()
        .filter_map(|file| file.split_once('/'))
        .filter(|(_, name)| !name.contains('/'))
        .filter(|(_, name)| {
            let lower = name.to_lowercase();
            HEADER_EXTENSIONS.iter().any(|ext| lower.ends_with(ext))
        })
        .map(|(dir, _)| dir.to_string())
        .collect();
    ctx.list_directories("")
        .into_iter()
        .filter(|dir| CONVENTION_DIRS.contains(&dir.to_lowercase().as_str()) || with_headers.contains(dir))
        .collect()
}

impl ProjectConfig {
    /// The project's C and C++ include directories, project-relative, in search order: the ones its compilation
    /// database names when it has one, else the root directories its layout marks as include directories. Read once.
    pub fn cpp_include_dirs(&self, ctx: &dyn ResolutionContext) -> &[String] {
        self.cpp_include_dirs
            .get_or_init(|| compile_db_include_dirs(ctx).unwrap_or_else(|| layout_include_dirs(ctx)))
    }
}
