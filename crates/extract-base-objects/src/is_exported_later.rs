//! Late exports recognize an entire ASCII binding, including dollar signs, without substring matches.

use extract_base_context::ExtractorContext;
pub(crate) fn is_exported_later(ctx: &ExtractorContext, name: &str) -> bool {
    if !regex::Regex::new(r"^[A-Za-z_$][A-Za-z0-9_$]*$").is_ok_and(|re| re.is_match(name)) {
        return false;
    }
    regex::Regex::new(&format!(
        r"(?m)^[ \t]*export\s+(?:default\s+{}\s*;?[ \t]*$|\{{(?:[^}}]*[^0-9A-Za-z_$}}])?{}(?:[^0-9A-Za-z_$}}][^}}]*)?\}})",
        regex::escape(name),
        regex::escape(name)
    ))
    .is_ok_and(|re| re.is_match(ctx.source))
}
