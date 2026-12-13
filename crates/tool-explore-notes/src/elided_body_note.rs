//! A body window's continuation is an explicit line-range explore query, not another copy of its head.
pub fn elided_body_note(path: &str, name: &str, from: u32, to: u32) -> String {
    format!("\n… lines {from}-{to} of `{name}` elided — explore `{path}:{from}-{to}` returns them")
}
