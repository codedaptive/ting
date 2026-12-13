//! The ignored-repositories offer for a known list of repositories: warning, hint, prompt and re-index (part of the
//! fork's `offerIndexIgnoredRepos`, `codegraph.ts:559-635`).

use cli_index_progress::{format_number, index_result_from_build_answer, log_line, print_index_result, LogStyle};
use ::builder::BuildAnswer;
use ::cli_support::{ClackLevel, Glyphs};
use ::source_files::add_include_ignored_patterns;
use ::source_model::include_ignored_pattern_for;
use ::source_data::PROJECT_CONFIG_FILENAME;
use std::io::{self, BufRead, Write};
use std::path::Path;

/// How many repository names the warning lists before it counts the rest (the fork's `SHOWN`).
const SHOWN: usize = 6;

/// The offer for `repos` (root-relative, trailing slash), each line in `style`: a warning naming the first six,
/// then, when not `interactive`, the `includeIgnored` hint and None. Interactive, a yes/no prompt on `out` answered
/// from one line of `input` (default yes; EOF, a cancel key, `n` or `no` decline with the hint). Yes adds the
/// patterns to the project configuration (a failure is an error line, the hint and None), then runs `reindex` with
/// `out`, prints its result and answers it.
pub fn offer_for_repos(
    root: &Path, repos: &[String], interactive: bool, style: LogStyle,
    reindex: &mut dyn FnMut(&mut dyn Write) -> io::Result<BuildAnswer>, input: &mut dyn BufRead, g: &Glyphs,
    out: &mut dyn Write,
) -> io::Result<Option<BuildAnswer>> {
    let line = |level: ClackLevel, message: &str, out: &mut dyn Write| log_line(style, level, message, g, out);
    let one = repos.len() == 1;
    let count = format_number(repos.len());
    let names = repos.iter().take(SHOWN).map(|r| r.strip_suffix('/').unwrap_or(r)).collect::<Vec<_>>().join(", ");
    let extra = if repos.len() > SHOWN { format!(" (+{} more)", format_number(repos.len() - SHOWN)) } else { String::new() };
    let (what, were) = if one {
        ("a nested git repository".to_string(), "it was")
    } else {
        (format!("{count} nested git repositories"), "they were")
    };
    line(ClackLevel::Warn, &format!("Your .gitignore excludes {what} here, so {were} not indexed: {names}{extra}."), out)?;
    let patterns: Vec<String> = repos.iter().map(|r| include_ignored_pattern_for(r)).collect();
    let hint = |out: &mut dyn Write| -> io::Result<Option<BuildAnswer>> {
        print_hint(one, &patterns, style, g, out)?;
        Ok(None)
    };
    if !interactive || !confirm(one, &count, input, out)? {
        return hint(out);
    }
    let added = match add_include_ignored_patterns(root, &patterns) {
        Ok(added) => added,
        Err(e) => {
            line(ClackLevel::Error, &format!("Could not update {PROJECT_CONFIG_FILENAME}: {e}"), out)?;
            return hint(out);
        },
    };
    let entries = if added == 1 { "entry" } else { "entries" };
    line(ClackLevel::Success,
        &format!("Added {} {entries} to {PROJECT_CONFIG_FILENAME} {} re-indexing…", format_number(added), g.dash), out)?;
    let build = reindex(out)?;
    print_index_result(&index_result_from_build_answer(&build), true, style, g, out)?;
    Ok(Some(build))
}

/// The fork's `manualHint`: how to opt the repositories in by hand, with the `includeIgnored` snippet whose
/// patterns are JSON strings, as `JSON.stringify` writes them.
fn print_hint(one: bool, patterns: &[String], style: LogStyle, g: &Glyphs, out: &mut dyn Write) -> io::Result<()> {
    let (its, it) = if one { ("it's", "it") } else { ("they're", "them") };
    let message = format!("If {its} your code, add {it} to {PROJECT_CONFIG_FILENAME} and re-index:");
    log_line(style, ClackLevel::Info, &message, g, out)?;
    let quoted = patterns.iter().map(|p| serde_json::Value::from(p.as_str()).to_string()).collect::<Vec<_>>().join(", ");
    log_line(style, ClackLevel::Info, &format!("  {{ \"includeIgnored\": [{quoted}] }}"), g, out)
}

/// The fork's `clack.confirm` (initial value yes) as one prompt line, read as `read_hook_choice` reads its answer:
/// EOF or a line holding Ctrl-C or Escape cancels, `n` or `no` declines, anything else (an empty line too) accepts.
fn confirm(one: bool, count: &str, input: &mut dyn BufRead, out: &mut dyn Write) -> io::Result<bool> {
    let (these, them) = if one { ("it".to_string(), "it") } else { (format!("these {count}"), "them") };
    writeln!(out, "Index {these} now? Adds {them} to {PROJECT_CONFIG_FILENAME}. (Y/n) ")?;
    out.flush()?;
    let mut answer = String::new();
    if input.read_line(&mut answer)? == 0 || answer.contains(['\u{3}', '\u{1b}']) {
        return Ok(false);
    }
    Ok(!matches!(answer.trim().to_lowercase().as_str(), "n" | "no"))
}
