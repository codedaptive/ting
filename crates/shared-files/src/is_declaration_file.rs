//! `is_declaration_file`: a TypeScript declaration file, `.d.ts`, `.d.mts` or `.d.cts`.

/// Whether `path` is a TypeScript declaration file, the kind that declares a module whole, its extension matched
/// without regard to case (fork `DECLARATION_FILE`, `/\.d\.[cm]?ts$/i`, ambient-modules.ts:59-63 at 4fdda779).
pub fn is_declaration_file(path: &str) -> bool {
    let path = path.to_ascii_lowercase();
    [".d.ts", ".d.mts", ".d.cts"]
        .iter()
        .any(|ext| path.ends_with(ext))
}
