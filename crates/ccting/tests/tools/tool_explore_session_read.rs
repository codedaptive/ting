//! Readers of what a test sees: a project's record in a probe report, the paths an answer points back at or a record
//! delivered, and the UTF-16 length a record counts. Each is pure over the JSON or text it is given.
use std::path::Path;

use serde_json::Value;

/// The record of the project at `root` in a probe report, or None when the session has none for it.
pub fn project_of<'a>(status: &'a Value, root: &Path) -> Option<&'a Value> {
    let key = root.to_string_lossy().into_owned();
    status["projects"]
        .as_array()?
        .iter()
        .find(|p| p["projectRoot"].as_str() == Some(key.as_str()))
}

/// The call count since this project's retained state was created; zero when absent. Project eviction resets it.
pub fn call_count(status: &Value, root: &Path) -> u64 {
    project_of(status, root).and_then(|p| p["callCount"].as_u64()).unwrap_or(0)
}

/// The sorted paths a retained call recorded as delivered.
pub fn recorded_paths(status: &Value, root: &Path, call: usize) -> Vec<String> {
    let project = project_of(status, root).unwrap();
    let mut paths: Vec<String> = project["calls"][call]["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["path"].as_str().unwrap().to_string())
        .collect();
    paths.sort();
    paths
}

/// The file paths named by the back-reference lines of an answer, in order.
pub fn pointed_at(text: &str) -> Vec<String> {
    text.lines()
        .filter(|line| line.contains("Already sent earlier in this conversation"))
        .filter_map(|line| line.split('`').nth(1).map(str::to_string))
        .collect()
}

/// The other fixture file.
pub fn other_file(path: &str) -> &'static str {
    if path == "src/alpha.ts" {
        "src/beta.ts"
    } else {
        "src/alpha.ts"
    }
}

/// The UTF-16 length of a text, as the record counts response bytes.
pub fn utf16(text: &str) -> u64 {
    text.encode_utf16().count() as u64
}

/// The paths whose section in `text` carries a fenced source body, in order. A back-referenced section keeps its header
/// without a body, so it is not listed.
pub fn sourced_paths(text: &str) -> Vec<String> {
    text.split('\n')
        .filter_map(|line| line.strip_prefix("**`")?.split('`').next().map(str::to_string))
        .filter(|path| section_source(text, path).is_some())
        .collect()
}

/// The entry for `path` among the files call `call` recorded, or None when that call recorded no span of it.
pub fn recorded_file<'a>(status: &'a Value, root: &Path, call: usize, path: &str) -> Option<&'a Value> {
    project_of(status, root)?["calls"][call]["files"]
        .as_array()?
        .iter()
        .find(|file| file["path"].as_str() == Some(path))
}

/// Whether the inclusive spans in a record's `ranges` cover `line`.
pub fn covers_line(ranges: &Value, line: u64) -> bool {
    ranges
        .as_array()
        .unwrap()
        .iter()
        .any(|r| r["start"].as_u64().unwrap() <= line && line <= r["end"].as_u64().unwrap())
}

/// The lines of the fenced source under the section header that names `path`, parsed from that section alone. Lines
/// split on `\n` only, as the renderer's own line model does, so a carriage return stays in its line's bytes. None when
/// the answer shows no source section for `path`.
pub fn section_source<'a>(text: &'a str, path: &str) -> Option<Vec<&'a str>> {
    let header = format!("**`{path}`**");
    let mut lines = text.split('\n').skip_while(|line| !line.starts_with(&header));
    lines.next()?;
    let mut body = Vec::new();
    let mut fenced = false;
    for line in lines {
        if !fenced {
            if line.starts_with("```") {
                fenced = true;
            } else if line.starts_with("**`") {
                return None;
            }
        } else if line == "```" {
            return Some(body);
        } else {
            body.push(line);
        }
    }
    None
}

/// Asserts that every recorded line of `path`, blank and terminal lines included, appears in its own fenced section as
/// `N<TAB>` followed by the disk line's exact bytes. Lines split on `\n` as the renderer's line model does, so a file
/// ending in a newline has an empty terminal line that a range can record and the answer must show. A recorded line
/// past that model's last line fails, and so does a line the section omits or alters.
pub fn assert_delivered_exactly(text: &str, path: &str, ranges: &Value, disk: &str) {
    let source = section_source(text, path)
        .unwrap_or_else(|| panic!("{path} is recorded but has no source section: {text}"));
    let disk_lines: Vec<&str> = disk.split('\n').collect();
    for range in ranges.as_array().unwrap() {
        let (start, end) = (range["start"].as_u64().unwrap(), range["end"].as_u64().unwrap());
        for line in start..=end {
            let content = disk_lines.get(line as usize - 1).unwrap_or_else(|| {
                panic!("{path} records line {line}, past the {} lines the file splits into", disk_lines.len())
            });
            let shown = format!("{line}\t{content}");
            assert!(
                source.iter().any(|shown_line| *shown_line == shown),
                "{path}:{line} is recorded but its exact bytes are not in its own section: {text}"
            );
        }
    }
}
