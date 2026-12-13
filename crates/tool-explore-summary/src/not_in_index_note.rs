//! Absence is stated only for names whose global lexical proof was checked by the project.
use shared::PROGRAM_NAME;

pub(crate) fn not_in_index_note(names: &[String], with_results: bool) -> String {
    let one = names.len() == 1;
    let effect = if with_results {
        format!(", so the code below matches the query's other words, not {}.", if one { "it" } else { "them" })
    } else {
        ".".into()
    };
    format!(
        "> **Not in the index:** {}. No indexed symbol, file, signature or comment uses {}{} If {} defined in this project, the file{} defining {} {} not indexed: `{PROGRAM_NAME} status` shows what is. If {} in a folder skipped by default, like `build/` or `dist/`, the user can include that folder by adding a re-include such as `!/build/` to `.gitignore`.",
        names.iter().map(|n| format!("`{n}`")).collect::<Vec<_>>().join(", "),
        if one { "this name" } else { "these names" }, effect,
        if one { "it is" } else { "they are" }, if one { "" } else { "s" },
        if one { "it" } else { "them" }, if one { "is" } else { "are" },
        if one { "it lives" } else { "they live" },
    )
}
