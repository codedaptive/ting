//! Takes spec rule 53's state footer out of one answer, so an overlay's answer and a fresh index's compare.
use serde_json::Value;

/// `answer` in lib.sh's capture form (stdout; then `--- stderr ---` and stderr when any; then `--- exit <code> ---`)
/// without the state footer of spec rule 53 (docs/SPEC-ting-server.md:247-249). An overlay answer
/// names two layers and a fresh index's answer one, so the footer alone differs between the two sides.
/// - When stdout parses as a JSON object, its top-level `indexState` key is removed (nested keys stay) and the object
///   is rendered pretty (`{:#}`, serde_json's to_string_pretty layout, as the server renders) with a final newline.
/// - Every line `Index: <revision> write <count>` is removed, on stdout or stderr.
///
/// Everything else stays: the completeness claim (`Complete.`, `May be missing edges:`, `completeness`; rule 45) and
/// the stale files (`Stale:`, `staleFiles`; rule 53) are content, and the stderr and exit trailer lines stay.
pub fn strip_index_state(answer: &str) -> String {
    let lines: Vec<&str> = answer.split_inclusive('\n').collect();
    let trailer = lines
        .iter()
        .position(|line| line.trim_end_matches('\n') == "--- stderr ---")
        .or_else(|| lines.iter().rposition(|line| is_exit(line)))
        .unwrap_or(lines.len());
    let stdout = lines[..trailer].concat();
    let stdout = match serde_json::from_str::<Value>(&stdout) {
        Ok(Value::Object(mut object)) => {
            object.remove("indexState");
            format!("{:#}\n", Value::Object(object))
        }
        _ => without_footer(&lines[..trailer]),
    };
    stdout + &without_footer(&lines[trailer..])
}

/// `lines` joined, without the `Index: <revision> write <count>` lines (a revision may read `no revision`).
fn without_footer(lines: &[&str]) -> String {
    lines.iter().copied().filter(|line| !is_footer(line)).collect()
}

fn is_footer(line: &str) -> bool {
    line.trim_end_matches('\n')
        .strip_prefix("Index: ")
        .and_then(|rest| rest.rsplit_once(" write "))
        .is_some_and(|(revision, count)| {
            !revision.is_empty() && !count.is_empty() && count.bytes().all(|b| b.is_ascii_digit())
        })
}

fn is_exit(line: &str) -> bool {
    let line = line.trim_end_matches('\n');
    line.starts_with("--- exit ") && line.ends_with(" ---")
}
