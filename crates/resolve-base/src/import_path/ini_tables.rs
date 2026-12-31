use crate::cached_regex::cached_regex;

pub(crate) fn ini_tables(content: &str) -> Vec<(String, String)> {
    let Some(header) = cached_regex(r"(?mR)^[ \t]*\[([^\[\]\n]+)\][ \t]*(?:#.*)?$") else {
        return Vec::new();
    };
    let mut headers = header.captures_iter(content).peekable();
    let mut tables = Vec::new();
    while let Some(capture) = headers.next() {
        let Some(header) = capture.get(0) else { continue };
        let end = headers
            .peek()
            .and_then(|next| next.get(0))
            .map_or(content.len(), |m| m.start());
        tables.push((capture[1].trim().replace(['"', '\''], ""), content[header.end()..end].to_owned()));
    }
    tables
}
