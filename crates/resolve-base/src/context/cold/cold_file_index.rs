use crate::context::stem_index::stem_index;
use ::shared::FileRecord;
use std::collections::{HashMap, HashSet};

pub(super) struct ColdFileIndex {
    pub(super) all_files: Vec<String>,
    pub(super) indexed_files: HashSet<String>,
    pub(super) indexed_dirs: HashSet<String>,
    pub(super) declared_test_paths: HashSet<String>,
    pub(super) files_by_stem: HashMap<String, Vec<String>>,
}
impl ColdFileIndex {
    pub(super) fn new(raw_files: &[FileRecord]) -> Self {
        let mut last_file: HashMap<&str, &FileRecord> = HashMap::with_capacity(raw_files.len());
        for f in raw_files {
            last_file.insert(f.path.as_str(), f);
        }
        let mut indexed_files: HashSet<String> = HashSet::with_capacity(last_file.len());
        let mut declared_test_paths: HashSet<String> = HashSet::new();
        for f in last_file.into_values() {
            indexed_files.insert(f.path.clone());
            if f.test_level.is_some() {
                declared_test_paths.insert(f.path.clone());
            }
        }
        let mut all_files: Vec<String> = indexed_files.iter().cloned().collect();
        all_files.sort();
        let files_by_stem = stem_index(&all_files);

        let mut indexed_dirs: HashSet<String> = HashSet::new();
        indexed_dirs.insert(String::new());
        for f in &all_files {
            let mut cur = f.as_str();
            while let Some(pos) = cur.rfind('/') {
                cur = &cur[..pos];
                if !indexed_dirs.insert(cur.to_string()) {
                    break;
                }
            }
        }
        Self {
            all_files,
            indexed_files,
            indexed_dirs,
            declared_test_paths,
            files_by_stem,
        }
    }
}
