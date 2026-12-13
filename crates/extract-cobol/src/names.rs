use ::extract_base::tree_sitter::WalkSource;
use ::tree_sitter::Node;
use super::is_js_space_char;
use super::js_trimmed;
use super::named_children;
use super::strip_quotes;

/// The header's first word, its trailing period dropped: `PARA-NAME.` is `PARA-NAME`, `SEC-NAME SECTION.` is
/// `SEC-NAME`.
pub(crate) fn header_name<'s>(header: Node, source: WalkSource<'s>) -> &'s str {
    let text = js_trimmed(source.node_text(header));
    let text = js_trimmed(text.strip_suffix('.').unwrap_or(text));
    text.split(is_js_space_char).next().unwrap_or(text)
}

/// The text of `identification_division > program_name`, trimmed, unquoted, then without one trailing period;
/// None when the program has no such child.
pub(crate) fn program_name<'s>(program: Node, source: WalkSource<'s>) -> Option<&'s str> {
    let division = named_children(program).into_iter().find(|c| c.kind() == "identification_division")?;
    let name = named_children(division).into_iter().find(|c| c.kind() == "program_name")?;
    let text = strip_quotes(js_trimmed(source.node_text(name)));
    Some(text.strip_suffix('.').unwrap_or(text))
}
