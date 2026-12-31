use super::offer_for_repos;
use crate::index_support::{index_result_from_build_answer, print_index_result, LogStyle};
use ::builder::BuildAnswer;
use ::cli_support::Glyphs;
use ::source_files::{find_unindexed_ignored_repos, load_scan_config};
use std::io::{self, BufRead, Write};
use std::path::Path;

pub(crate) fn offer_index_ignored_repos(
    root: &Path, interactive: bool, style: LogStyle, reindex: &mut dyn FnMut(&mut dyn Write) -> io::Result<Option<Result<BuildAnswer, String>>>,
    input: &mut dyn BufRead, g: &Glyphs, out: &mut dyn Write,
) -> io::Result<Option<Result<BuildAnswer, String>>> {
    let repos = find_unindexed_ignored_repos(root, &load_scan_config(root));
    if repos.is_empty() {
        return Ok(None);
    }
    let answer = offer_for_repos(root, &repos, interactive, style, reindex, input, g, out)?;
    if let Some(Ok(build)) = &answer {
        print_index_result(&index_result_from_build_answer(build), true, style, g, out)?;
    }
    Ok(answer)
}
