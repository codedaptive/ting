//! A symbol answer's span against the file's bytes (SPEC-ting-xiu.md:13).
use serde_json::Value;

/// `Ok` when `source` is exactly `bytes[start_byte..end_byte]` as UTF-8, the 1-based line holding `start_byte` is
/// `start_line` and the line holding the span's last byte (`end_byte - 1`) is `end_line`. Offsets are bytes, so a
/// span counted in characters fails on a file with multi-byte text before it.
pub fn check_span(answer: &Value, bytes: &[u8]) -> Result<(), String> {
    let number = |field: &str| {
        answer[field]
            .as_u64()
            .and_then(|n| usize::try_from(n).ok())
            .ok_or_else(|| format!("no {field}"))
    };
    let (start, end) = (number("start_byte")?, number("end_byte")?);
    let (start_line, end_line) = (number("start_line")?, number("end_line")?);
    let source = answer["source"].as_str().ok_or("no source")?;
    if start >= end || end > bytes.len() {
        return Err(format!("span {start}..{end} is not inside the file's {} bytes", bytes.len()));
    }
    let span = std::str::from_utf8(&bytes[start..end]).map_err(|_| format!("bytes {start}..{end} are not UTF-8"))?;
    if span != source {
        return Err(format!("source is not bytes {start}..{end} ({span:?})"));
    }
    let line_of = |at: usize| 1 + bytes[..at].iter().filter(|&&b| b == b'\n').count();
    if (line_of(start), line_of(end - 1)) != (start_line, end_line) {
        return Err(format!(
            "lines {start_line}-{end_line}, but bytes {start}..{end} are on lines {}-{}",
            line_of(start),
            line_of(end - 1)
        ));
    }
    Ok(())
}
