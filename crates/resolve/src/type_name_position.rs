use crate::swift::labels::call_site_text;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;

pub(crate) fn type_name_position(
    o: &UnresolvedRef,
    written: &str,
    separator: &str,
    ctx: &dyn ResolutionContext,
) -> (u32, u32) {
    let offset = call_site_text(&o.file_path, o.line, o.column, ctx)
        .and_then(|text| type_offset(&text, written, separator))
        .unwrap_or(0);
    (o.line, o.column + offset)
}

fn type_offset(text: &str, written: &str, separator: &str) -> Option<u32> {
    let mut rest = text;
    let mut segments = written.split(separator).peekable();
    while let Some(segment) = segments.next() {
        let start = rest.trim_start_matches([' ', '\t']);
        let after = start.strip_prefix(segment)?;
        if segments.peek().is_none() {
            if after.starts_with(|c: char| c == '_' || c.is_alphanumeric()) {
                return None;
            }
            return u32::try_from(text[..text.len() - start.len()].encode_utf16().count()).ok();
        }
        rest = after.trim_start_matches([' ', '\t']).strip_prefix(separator)?;
    }
    None
}
