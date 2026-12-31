//! Reading one Done 15 case's folder. No sibling test: it reads files on disk; run_done_15 is its one caller, and the
//! case judges' tests cover what it hands them.
use std::fs;
use std::path::Path;

use super::CaseFiles;

/// The case `case` from `<answers>/case/<case>/`: every `*.txt` there by its stem, and facts.tsv's
/// `<key>\t<value>` lines. A missing folder is a case with no answers, which its judge reports NOT RUN; a file that
/// cannot be read, or a facts line with no tab, is Err.
pub fn read_case_files(answers: &Path, case: &str) -> Result<CaseFiles, String> {
    let dir = answers.join("case").join(case);
    let mut files = CaseFiles { case: case.to_string(), ..CaseFiles::default() };
    if !dir.exists() {
        return Ok(files);
    }
    let read = |path: &Path| fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()));
    for entry in fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let path = entry.map_err(|e| format!("{}: {e}", dir.display()))?.path();
        if path.extension().is_some_and(|ext| ext == "txt") {
            let step = path.file_stem().map(|stem| stem.to_string_lossy().into_owned()).unwrap_or_default();
            files.steps.insert(step, read(&path)?);
        }
    }
    let facts = dir.join("facts.tsv");
    if facts.exists() {
        for line in read(&facts)?.lines().filter(|line| !line.is_empty()) {
            let (key, value) = line.split_once('\t').ok_or(format!("{}: no tab in `{line}`", facts.display()))?;
            files.facts.insert(key.to_string(), value.to_string());
        }
    }
    Ok(files)
}
