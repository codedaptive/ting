use std::collections::HashMap;

#[derive(Debug, Default)]
pub struct ScanSkipStats {
    pub unsupported_by_extension: HashMap<String, usize>,
    pub ignored_paths: usize,
    pub passed_over_code: usize,
    pub passed_over_data: usize,
    pub not_indexed_unnamed: usize,
    pub ignored_data: usize,
}
