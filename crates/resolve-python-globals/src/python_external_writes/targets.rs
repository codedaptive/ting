use super::*;

/// Whether `target` is `<alias>.<name>`, optionally annotated (`: T`, no `=`), for one of `aliases`.
pub(super) fn exact_target(target: &str, aliases: &[String], name: &str) -> bool {
    aliases.iter().any(|alias| {
        target
            .strip_prefix(alias.as_str())
            .and_then(|rest| rest.strip_prefix('.'))
            .and_then(|rest| rest.strip_prefix(name))
            .is_some_and(|rest| {
                rest.is_empty() || rest.trim_start().strip_prefix(':').is_some_and(|t| !t.contains('='))
            })
    })
}

/// The Python files that may write `name`, in path order: text spelling `.name`, `'name`, `"name` or `__dict__`.
pub(super) fn write_candidates(name: &str, ctx: &dyn ResolutionContext) -> Vec<String> {
    let spellings = [format!(".{name}"), format!("'{name}"), format!("\"{name}")];
    let mut files: Vec<String> = ctx
        .get_all_files()
        .into_iter()
        .filter(|f| f.ends_with(".py") || f.ends_with(".pyi"))
        .filter(|f| {
            ctx.read_file(f).is_some_and(|text| {
                text.contains("__dict__") || spellings.iter().any(|s| text.contains(s.as_str()))
            })
        })
        .collect();
    files.sort();
    files
}

/// Whether `statement` writes `name` dynamically (fork :1281-1282): `setattr(<recv>, '<name>'` or
/// `patch.object(<recv>, '<name>'` after a word boundary, or `<recv>.__dict__` followed by `[` or `.update(`.
pub(super) fn dynamic_write(statement: &str, name: &str, receivers: Option<&[String]>) -> bool {
    let receiver = receivers.map_or_else(
        || "[A-Za-z0-9_.]+".to_string(),
        |rs| format!("(?:{})", rs.iter().map(|r| ::regex::escape(r)).collect::<Vec<_>>().join("|")),
    );
    let call = format!(
        r#"(?-u:\b)(?:setattr|patch\.object)\s*\(\s*{receiver}\s*,\s*['"]{}['"]"#,
        ::regex::escape(name)
    );
    cached_regex(&call).is_some_and(|re| re.is_match(statement))
        || statement.match_indices(".__dict__").any(|(at, dict)| {
            receiver_ends_at(statement, at, receivers)
                && DICT_WRITE.as_ref().is_some_and(|re| re.is_match(&statement[at + dict.len()..]))
        })
}

/// Whether the assignment target `target` matches the fork's `(?<![\w.])<recv>\.<name>\b(?!\s*[.\[(])`
/// (name-matcher.ts:1279), `\w` ASCII: a `.<name>` right after a receiver (`receiver_ends_at`), ending at a word
/// boundary and not followed, after any whitespace, by `.`, `[` or `(` (an attribute read further, not written).
/// Rust's regex has no look-around, so each `.<name>` is checked by hand.
pub(super) fn attribute_target(target: &str, name: &str, receivers: Option<&[String]>) -> bool {
    let attribute = format!(".{name}");
    target.match_indices(attribute.as_str()).any(|(at, _)| {
        let rest = &target[at + attribute.len()..];
        receiver_ends_at(target, at, receivers)
            && name.chars().next_back().is_some_and(is_python_word_char)
                != rest.chars().next().is_some_and(is_python_word_char)
            && !matches!(rest.trim_start().chars().next(), Some('.' | '[' | '('))
    })
}

/// Whether a receiver ends at byte `at` of `text`, its run not inside a longer dotted name (the fork's
/// `(?<![\w.])`). With `receivers` it is one of them; without, any dotted run of word characters and `.`, so one
/// word character or `.` right before `at` is enough.
fn receiver_ends_at(text: &str, at: usize, receivers: Option<&[String]>) -> bool {
    let dotted = |c: char| is_python_word_char(c) || c == '.';
    let head = &text[..at];
    match receivers {
        None => head.chars().next_back().is_some_and(dotted),
        Some(receivers) => receivers.iter().any(|r| {
            head.strip_suffix(r.as_str()).is_some_and(|before| !before.chars().next_back().is_some_and(dotted))
        }),
    }
}
