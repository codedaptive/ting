use tool_explore_guards::*;
pub(crate) fn label(language: &str, text: &str, needle: &str) -> String {
    let at = text.find(needle).unwrap();
    let before = &text[..at];
    let row = before.bytes().filter(|b| *b == b'\n').count();
    let column = before.rsplit('\n').next().unwrap().len();
    branch_guards_in_source(text, language, u32::try_from(row + 1).unwrap(), Some(u32::try_from(column).unwrap()))
        .unwrap()
        .iter()
        .map(branch_guard_label)
        .collect::<Result<Vec<_>, _>>()
        .unwrap()
        .join(" && ")
}
