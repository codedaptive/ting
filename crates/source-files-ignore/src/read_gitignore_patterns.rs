//! `read_gitignore_patterns`: the lines of an ignore file, or none when it is not ignore text.

use std::fs;
use std::path::Path;

use source_files_content::is_valid_utf8;

/// The fork's `readGitignorePatterns`, never failing. An unreadable file is treated as absent. A file holding a NUL
/// or invalid UTF-8 (such as one encrypted in place by endpoint-security software) is not patterns at all and is
/// skipped whole. Otherwise its lines; a line that does not compile is dropped when the rules are built
/// (`GitignoreRules::from_lines`).
pub fn read_gitignore_patterns(path: &Path) -> Vec<String> {
    let Ok(bytes) = fs::read(path) else {
        return Vec::new();
    };
    if bytes.contains(&0) || !is_valid_utf8(&bytes) {
        return Vec::new();
    }
    String::from_utf8_lossy(&bytes).lines().map(str::to_string).collect()
}
