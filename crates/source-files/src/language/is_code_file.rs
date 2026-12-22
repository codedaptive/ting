use super::is_source_file;
use super::linguist_programming_extensions::LINGUIST_PROGRAMMING_EXTENSIONS;

pub fn is_code_file(path: &str) -> bool {
    if is_source_file(path, None, None) {
        return true;
    }
    let name = path.rsplit('/').next().unwrap_or_default();
    let Some(dot) = name.rfind('.').filter(|&dot| dot > 0) else {
        return false;
    };
    LINGUIST_PROGRAMMING_EXTENSIONS.binary_search(&name[dot..].to_lowercase().as_str()).is_ok()
}
