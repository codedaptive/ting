use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use super::LineageRun;

pub fn read_lineage_run(dir: &Path) -> Result<LineageRun, String> {
    let name = file_name(dir);
    let facts = read(&dir.join("facts.tsv"))?
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(key, value)| (key.to_owned(), value.to_owned()))
        .collect();
    let mut pairs = BTreeMap::new();
    let mut guidance = Vec::new();
    let mut ninth = Vec::new();
    let mut parent_moves = Vec::new();
    for case in entries(dir)?.into_iter().filter(|path| path.is_dir()) {
        match file_name(&case).as_str() {
            "guidance" => guidance.extend(read_files(&case, ".txt")?),
            "ninth" => ninth.extend(read_files(&case, "")?),
            "parent-moves" => parent_moves.extend(read_files(&case, "")?),
            "depth" => {}
            case_name => {
                for step in entries(&case)?.into_iter().filter(|path| path.is_dir()) {
                    let prefix = format!("{name}/{case_name}/{}", file_name(&step));
                    read_pairs(&step, &prefix, &mut pairs)?;
                }
            }
        }
    }
    guidance.sort();
    ninth.sort();
    parent_moves.sort();
    let steps = pairs.into_iter().map(|(id, (ting, expected))| (id, ting, expected)).collect();
    Ok(LineageRun { name, facts, steps, guidance, ninth, parent_moves })
}

fn read_files(dir: &Path, suffix: &str) -> Result<Vec<(String, String)>, String> {
    let mut files = Vec::new();
    for path in entries(dir)? {
        if let Some(key) = file_name(&path).strip_suffix(suffix) {
            files.push((key.to_owned(), read(&path)?));
        }
    }
    Ok(files)
}

fn read_pairs(dir: &Path, prefix: &str, pairs: &mut BTreeMap<String, (String, String)>) -> Result<(), String> {
    for path in entries(dir)? {
        let name = file_name(&path);
        if let Some(query) = name.strip_suffix(".ting.txt") {
            pairs.entry(format!("{prefix}/{query}")).or_default().0 = read(&path)?;
        } else if let Some(query) = name.strip_suffix(".expected.txt") {
            pairs.entry(format!("{prefix}/{query}")).or_default().1 = read(&path)?;
        }
    }
    Ok(())
}

fn file_name(path: &Path) -> String {
    path.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

fn entries(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let error = |e: std::io::Error| format!("{}: {e}", dir.display());
    fs::read_dir(dir).map_err(error)?.map(|entry| entry.map(|e| e.path()).map_err(error)).collect()
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}
