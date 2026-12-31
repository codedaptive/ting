use ::source_files::PROJECT_CONFIG_FILENAME;

pub(crate) fn is_scope_file(path: &str) -> bool {
    matches!(
        path.rsplit('/').next(),
        Some(".gitignore" | PROJECT_CONFIG_FILENAME)
    )
}
