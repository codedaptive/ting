use tool_grep_index::result::GrepGroup;
use tool_grep_index::result::GrepHit;
use tool_grep_index::result::GrepResult;
use tool_grep_index::result::GrepSymbolRef;
use ::tool_support::text_search::GrepTruncated;

pub(super) fn result(
    pattern: &str,
    searched: usize,
    groups: Vec<GrepGroup>,
    strict: bool,
) -> GrepResult {
    GrepResult {
        pattern: pattern.into(),
        files_searched: searched,
        total_hits: groups.iter().map(|g| g.hits.len()).sum(),
        groups,
        truncated: GrepTruncated { files: 0, hits: 0 },
        saved: None,
        strict,
    }
}
pub(super) fn group(
    path: &str,
    name: &str,
    span: &str,
    degree: usize,
    hits: &[(u32, &str)],
) -> GrepGroup {
    GrepGroup {
        symbol: Some(GrepSymbolRef {
            id: format!("{path}#{name}"),
            name: name.into(),
            kind: "method".into(),
            path: path.into(),
            span: span.into(),
        }),
        path: path.into(),
        in_degree: degree,
        hits: hits
            .iter()
            .map(|(line, text)| GrepHit {
                line: *line,
                text: (*text).into(),
                cut_surrogate: None,
            })
            .collect(),
        questionable_in_degree: None,
        stale: false,
    }
}
pub(super) fn codex() -> GrepResult {
    let path = "apps/mootx01/Sources/mootx01/Commands/EnableCommand.swift";
    result(
        "CodexMemoryStore",
        103,
        vec![group(
            path,
            "EnableCommand.enableCodexMemory",
            "L73-L153",
            1,
            &[
                (
                    89,
                    "let previous = CodexMemoryStore.load(homeDirectory: home)",
                ),
                (
                    144,
                    "try CodexMemoryStore.save(configuration, homeDirectory: home)",
                ),
            ],
        )],
        false,
    )
}
