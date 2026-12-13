//! `is_code_file`: whether a path is a source file under spec rule 46.

use super::is_source_file;
use super::linguist_programming_extensions::LINGUIST_PROGRAMMING_EXTENSIONS;

/// Spec rule 46's source file: one Ting parses (`is_source_file`, whatever its kind), or one whose file name's
/// last-dot extension, lowercased, GitHub Linguist lists under a language of type `programming`. A name with no
/// extension, or only a leading dot (`.env`), that Ting does not parse is not code.
pub fn is_code_file(path: &str) -> bool {
    if is_source_file(path, None) {
        return true;
    }
    let name = path.rsplit('/').next().unwrap_or_default();
    let Some(dot) = name.rfind('.').filter(|&dot| dot > 0) else {
        return false;
    };
    LINGUIST_PROGRAMMING_EXTENSIONS
        .binary_search(&name[dot..].to_lowercase().as_str())
        .is_ok()
}
