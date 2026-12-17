//! `resolve_indexed_file`: the indexed file a path or basename names.

use ::shared_model::FileRecord;

use super::file_lookup::FileLookup;

/// Parse the fork's ASCII-digit line suffixes without a fallible regex initializer: `:12`, `:12-40`,
/// `#L12`, `#L12-40`, or `#L12-L40`. Return the suffix's byte length and its numeric spellings.
pub(crate) fn line_suffix(path: &str) -> Option<(usize, &str, Option<&str>)> {
    for (marker, allow_l) in [("#L", true), (":", false)] {
        let Some(at) = path.rfind(marker) else {
            continue;
        };
        let tail = &path[at + marker.len()..];
        let (start, end) = match tail.split_once('-') {
            Some((start, end)) => (
                start,
                Some(if allow_l {
                    end.strip_prefix('L').unwrap_or(end)
                } else {
                    end
                }),
            ),
            None => (tail, None),
        };
        let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
        if digits(start) && end.is_none_or(digits) {
            return Some((path.len() - at, start, end));
        }
    }
    None
}

/// The fork's `handleFileView` lookup: the argument, normalized (backslashes as `/`, leading `./` and `/` runs and
/// trailing `/` dropped) and compared ignoring case, names the file whose path it is, else the one file whose
/// path ends with `/<it>`, else the one file whose path contains it; several such files are the candidates. Only
/// when the literal spelling finds nothing is a line suffix read off and the rest looked up, so a file really named
/// `foo:12` is still found; the suffix then gives the read window.
pub fn resolve_indexed_file(files: &[FileRecord], arg: &str) -> FileLookup {
    let (file, candidates) = resolve_one(files, arg);
    let literal = FileLookup {
        file,
        candidates,
        shown: arg.to_string(),
        start: None,
        count: None,
    };
    if literal.file.is_some() {
        return literal;
    }
    let normalized = normalize(arg);
    let Some((suffix, first, last)) = line_suffix(&normalized) else {
        return literal;
    };
    let stripped = arg.get(..arg.len().saturating_sub(suffix)).unwrap_or("");
    if stripped.is_empty() {
        return literal;
    }
    let (file, candidates) = resolve_one(files, stripped);
    if file.is_none() && candidates.is_empty() {
        return literal;
    }
    // Preserve the JavaScript number for past-end output; counts only bound iteration and can saturate.
    let start = first.parse::<f64>().ok().filter(|s| s.is_finite() && *s > 0.0);
    let end = last.and_then(|number| number.parse::<f64>().ok());
    FileLookup {
        file,
        candidates,
        shown: stripped.to_string(),
        start,
        count: start.and_then(|s| end.filter(|&e| e >= s).map(|e| (e - s + 1.0) as usize)),
    }
}

/// One spelling looked up: the file it names, and the candidates when it names several.
fn resolve_one(files: &[FileRecord], want: &str) -> (Option<FileRecord>, Vec<FileRecord>) {
    let want = normalize(want).to_lowercase();
    if let Some(exact) = files.iter().find(|f| f.path.to_lowercase() == want) {
        return (Some(exact.clone()), Vec::new());
    }
    let tail = format!("/{want}");
    let mut found: Vec<FileRecord> = files
        .iter()
        .filter(|f| f.path.to_lowercase().ends_with(&tail))
        .cloned()
        .collect();
    if found.is_empty() {
        found = files
            .iter()
            .filter(|f| f.path.to_lowercase().contains(&want))
            .cloned()
            .collect();
    }
    if found.len() == 1 {
        return (found.pop(), Vec::new());
    }
    (None, found)
}

/// The fork's `normalize`: `\` as `/`, leading runs of `./` and `/` dropped, trailing `/` dropped.
fn normalize(path: &str) -> String {
    let slashed = path.replace('\\', "/");
    let mut rest = slashed.as_str();
    loop {
        let after_dot = rest.strip_prefix('.').unwrap_or(rest);
        let trimmed = after_dot.trim_start_matches('/');
        if trimmed.len() == after_dot.len() {
            break;
        }
        rest = trimmed;
    }
    rest.trim_end_matches('/').to_string()
}
