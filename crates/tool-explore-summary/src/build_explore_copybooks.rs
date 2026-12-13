//! Named COBOL includes are a location list, not fabricated static call edges.
use graph::graph::cobol_copybooks::{find_named_copybooks, MAX_COPYBOOK_INCLUDES};
use tool_support_focus::in_focus;
use tool_support_project::IndexedProject;
pub(crate) fn build_explore_copybooks(
    project: &IndexedProject,
    query: &str,
    prefixes: Option<&[String]>,
) -> Result<String, String> {
    let mut blocks = Vec::new();
    for mut copybook in find_named_copybooks(project.graph(), query) {
        copybook.files.retain(|n| in_focus(&n.file_path, prefixes));
        copybook.includes.retain(|n| in_focus(&n.file_path, prefixes));
        if copybook.files.is_empty() && copybook.includes.is_empty() {
            continue;
        }
        let name = copybook
            .includes
            .first()
            .map(|n| n.name.as_str())
            .or_else(|| {
                copybook.files.first().map(|n| n.name.rsplit_once('.').map_or(n.name.as_str(), |(stem, _)| stem))
            })
            .unwrap_or(&copybook.member);
        let source = if copybook.files.is_empty() {
            "no indexed source (typically a DB2 DCLGEN member, a compiler-supplied copybook such as SQLCA, or one kept outside this project)".into()
        } else {
            format!(
                "source {}",
                copybook.files.iter().map(|n| format!("`{}`", n.file_path)).collect::<Vec<_>>().join(", ")
            )
        };
        let count = copybook.includes.len();
        if count == 0 {
            blocks.push(format!("**COBOL copybook `{name}`** — {source}; nothing indexed includes it (no `COPY` or `EXEC SQL INCLUDE` of it).\n"));
            continue;
        }
        blocks.push(format!(
            "**COBOL copybook `{name}`** — {source}; included at {count}{} site{}:\n",
            if count >= MAX_COPYBOOK_INCLUDES { "+" } else { "" },
            if count == 1 { "" } else { "s" }
        ));
        for include in copybook.includes.iter().take(25) {
            let sql = include.signature.as_deref().is_some_and(|s| {
                s.trim_start().split_whitespace().next().is_some_and(|s| s.eq_ignore_ascii_case("EXEC"))
            });
            blocks.push(format!(
                "- `{}:{}` — {}",
                include.file_path,
                include.start_line,
                if sql { "EXEC SQL INCLUDE" } else { "COPY" }
            ));
        }
        if count > 25 {
            let files = copybook
                .includes
                .iter()
                .skip(25)
                .map(|n| &n.file_path)
                .collect::<std::collections::HashSet<_>>()
                .len();
            blocks.push(format!(
                "- … +{} more site{} in {files} file{}",
                count - 25,
                if count - 25 == 1 { "" } else { "s" },
                if files == 1 { "" } else { "s" }
            ));
        }
        blocks.push(String::new());
    }
    if let Some(error) = project.graph().take_error() {
        return Err(error.to_string());
    }
    Ok(blocks.join("\n"))
}
