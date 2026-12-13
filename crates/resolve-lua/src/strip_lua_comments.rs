//! `strip_lua_comments`: a Lua source without its comments.

/// `text` without its Lua comments: each `--[[ … ]]` long comment (with any level of `=`s, `--[==[ … ]==]`) cut to
/// the line breaks it spans, then each `--` to its line's end (fork `luaMemberIn`, name-matcher.ts:2644-2646). A `--[`
/// that opens no long comment, or one never closed, is a line comment.
pub(crate) fn strip_lua_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find("--[") {
        let opened = &rest[at + 3..];
        let level = opened.len() - opened.trim_start_matches('=').len();
        let close = format!("]{}]", "=".repeat(level));
        let span = opened[level..]
            .strip_prefix('[')
            .and_then(|body| body.find(&close))
            .map(|end| 3 + level + 1 + end + close.len());
        match span {
            Some(len) => {
                out.push_str(&rest[..at]);
                out.extend(rest[at..at + len].chars().filter(|&c| c == '\n'));
                rest = &rest[at + len..];
            }
            None => {
                out.push_str(&rest[..at + 1]);
                rest = &rest[at + 1..];
            }
        }
    }
    out.push_str(rest);
    out.split('\n').map(|line| line.find("--").map_or(line, |cut| &line[..cut])).collect::<Vec<_>>().join("\n")
}
