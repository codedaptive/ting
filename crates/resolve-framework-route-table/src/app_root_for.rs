//! The directory of the app a file belongs to (fork frameworks/expo-router.ts:577-593).

/// The conventional source directories that end an app root (expo-router.ts:589).
const SOURCE_DIRS: [&str; 4] = ["src", "pages", "app", "routes"];

/// The path up to the first `src/`, `pages/`, `app/` or `routes/` directory (`""` for a repository-root app);
/// otherwise the file's own folder with its trailing `/`, or `""` for a file at the root. Hand-written form of the
/// fork's `^((?:[^/]+/)*?)(?:src|pages|app|routes)/`, whose prefix directories are never empty.
pub fn app_root_for(file: &str) -> String {
    let mut start = 0;
    while let Some(slash) = file[start..].find('/') {
        let dir = &file[start..start + slash];
        if SOURCE_DIRS.contains(&dir) {
            return file[..start].to_string();
        }
        if dir.is_empty() {
            break;
        }
        start += slash + 1;
    }
    file.rfind('/').map_or(String::new(), |slash| file[..=slash].to_string())
}
