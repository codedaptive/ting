use ::shared::GitignoreRules;

pub(in crate::discover) fn include_reaches_below(patterns: &[String], folder: &str) -> bool {
    patterns.iter().any(|pattern| reaches(pattern, folder))
}

fn reaches(pattern: &str, folder: &str) -> bool {
    let text = pattern.trim_end_matches('/');
    if !text.contains('/') {
        return !text.is_empty();
    }
    let mut segments = text.trim_start_matches('/').split('/');
    for part in folder.split('/').filter(|part| !part.is_empty()) {
        let Some(segment) = segments.next() else {
            return true;
        };
        if segment == "**" {
            return true;
        }
        if !GitignoreRules::from_lines(&[format!("/{segment}")]).ignores(part) {
            return false;
        }
    }
    true
}
