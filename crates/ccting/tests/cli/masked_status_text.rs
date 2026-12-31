//! Masks the temporary project path, the kind rows (checked separately, in order), the DB size (SQLite's pages) and
//! each `Index:` line's write count (the server's catch-ups raise it) in text status, and drops the WAL size line
//! (shown according to checkpoint timing), so the CLI integration tests can pin the rest of the answer.
//! No sibling test: test support for the CLI integration tests, which prove it by reading through it.

pub(crate) fn masked_status_text(text: &str) -> String {
    let mut result = String::new();
    let mut in_kinds = false;
    let mut saw_kind = false;
    for line in text.split_inclusive('\n') {
        let content = line.strip_suffix('\n').unwrap_or(line);
        if in_kinds && !content.is_empty() {
            if !saw_kind {
                result.push_str("  <kinds>\n");
                saw_kind = true;
            }
            continue;
        }
        in_kinds = content == "Nodes by Kind:";
        if content.starts_with("  WAL Size:  ") {
            continue;
        }
        if let Some((revision, _)) = content.strip_prefix("Index: ").and_then(|rest| rest.rsplit_once(" write ")) {
            result.push_str(&format!("Index: {revision} write <N>"));
            if line.ends_with('\n') {
                result.push('\n');
            }
            continue;
        }
        if let Some(replacement) = replacement(content) {
            result.push_str(replacement);
            if line.ends_with('\n') {
                result.push('\n');
            }
        } else {
            result.push_str(line);
        }
    }
    result
}

fn replacement(line: &str) -> Option<&'static str> {
    if line.starts_with("Project: ") {
        Some("Project: <path>")
    } else if line.starts_with("  DB Size:   ") {
        Some("  DB Size:   <N> MB")
    } else {
        None
    }
}
