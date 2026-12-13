//! Reads an answer set from its folder.
use std::fs;
use std::io;
use std::path::Path;

use crate::answer_key::AnswerKey;
use crate::answer_set::AnswerSet;

/// Every answer under `dir`: each `<tool>/<query>.txt` file, at any depth below its tool folder. Files at the top
/// of `dir` and files that do not end in `.txt` are not answers (a README, a manifest) and are left out. A folder
/// that cannot be read is an error, never an empty set: an empty set would compare as "everything missing".
pub fn load_answer_set(dir: &Path) -> io::Result<AnswerSet> {
    let mut set = AnswerSet::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            let tool = entry.file_name().to_string_lossy().into_owned();
            collect(&entry.path(), &tool, "", &mut set)?;
        }
    }
    Ok(set)
}

/// Adds the answers under `dir` (the tool folder or one below it), naming each query by its path below the tool
/// folder with `/` between parts.
fn collect(dir: &Path, tool: &str, prefix: &str, set: &mut AnswerSet) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if entry.file_type()?.is_dir() {
            collect(&entry.path(), tool, &format!("{prefix}{name}/"), set)?;
        } else if let Some(stem) = name.strip_suffix(".txt") {
            let text = fs::read_to_string(entry.path())?;
            set.insert(AnswerKey::new(tool, &format!("{prefix}{stem}")), text);
        }
    }
    Ok(())
}
