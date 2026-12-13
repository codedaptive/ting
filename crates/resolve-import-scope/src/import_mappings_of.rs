//! `import_mappings_of`: a file's import mappings, read as the fork's context reads them (4fdda779 index.ts:1193-1207).

use resolve_base_model::context::ResolutionContext;
use resolve_base_imports::extract_import_mappings;
use resolve_base_model::types::ImportMapping;
use shared_model::Language;

/// The imports of `file_path`, read as `language`; none when the file cannot be read or is empty. The fork caches
/// these per file; reading again gives the same answer. The React component and jsx synthesis passes and the Vue
/// Router resolver read their files' imports through it.
pub fn import_mappings_of(
    file_path: &str,
    language: Language,
    ctx: &dyn ResolutionContext,
) -> Vec<ImportMapping> {
    match ctx.read_file(file_path) {
        Some(content) if !content.is_empty() => {
            extract_import_mappings(file_path, &content, language)
        }
        _ => Vec::new(),
    }
}
