//! `plan_frontload`: which indexed project the prompt hook front-loads (fork `planFrontload`, `directory.ts` :871).

use std::path::{Component, Path, PathBuf};

use super::frontload_plan::FrontloadPlan;
use super::frontload_probes::FrontloadProbes;

/// Directories the up-walk checks, the working directory included (the fork's loop bound).
const UP_WALK_DIRS: usize = 6;
/// Score of a sub-project whose path relative to the workspace root occurs in the prompt (`packages/api`).
const PATH_SCORE: u8 = 10;
/// Score of a sub-project whose directory name occurs in the prompt as a word (`api`).
const NAME_SCORE: u8 = 5;
/// Shorter names match too many prompts by accident (`ui`, `db`), so they never score.
const MIN_NAME_UTF16: usize = 3;

/// What the hook front-loads for `prompt` issued from `cwd`, shaped by where the indexes are:
/// 1. `cwd` or one of its nearest ancestors is indexed: that project.
/// 2. `cwd` is not indexed but looks like a workspace root: its indexed sub-projects. One is front-loaded alone;
///    of several, the one the prompt names (by relative path, else by directory name) is front-loaded and the
///    rest nudged; when the prompt names none, all are nudged rather than one guessed.
/// 3. Nothing indexed in reach: nothing.
///
/// `cwd` is made absolute and normalized lexically, without resolving symlinks (as the fork's `path.resolve`).
pub fn plan_frontload(cwd: &Path, prompt: &str, probes: &dyn FrontloadProbes) -> FrontloadPlan {
    let base = resolve(cwd);
    if let Some(root) = base.ancestors().take(UP_WALK_DIRS).find(|dir| probes.is_initialized(dir)) {
        return plan(Some(root.to_path_buf()), Vec::new(), false);
    }
    // The down-scan runs only from a workspace root, so a non-project directory such as home is a cheap no-op.
    if !probes.looks_like_project_root(&base) {
        return plan(None, Vec::new(), false);
    }
    let mut subs = probes.find_indexed_subproject_roots(&base);
    match subs.len() {
        0 => plan(None, Vec::new(), false),
        1 => plan(subs.pop(), Vec::new(), true),
        _ => match best_match(&base, &prompt.to_lowercase(), &subs) {
            Some(index) => {
                let root = subs[index].clone();
                subs.retain(|sub| *sub != root);
                plan(Some(root), subs, true)
            }
            None => plan(None, subs, true),
        },
    }
}

fn plan(explore_root: Option<PathBuf>, nudge_projects: Vec<PathBuf>, via_sub_scan: bool) -> FrontloadPlan {
    FrontloadPlan { explore_root, nudge_projects, via_sub_scan }
}

/// `cwd` against the process's working directory, with `.` and `..` folded lexically.
fn resolve(cwd: &Path) -> PathBuf {
    let absolute = std::path::absolute(cwd).unwrap_or_else(|_| cwd.to_path_buf());
    let mut out = PathBuf::new();
    for component in absolute.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

/// The index in `subs` of the sub-project the lowercased prompt names best: the higher score wins, a tie goes
/// to the shorter relative path, and the first scanned wins a full tie. `None` when no sub-project scores.
fn best_match(base: &Path, prompt: &str, subs: &[PathBuf]) -> Option<usize> {
    let mut best: Option<(usize, u8, usize)> = None;
    for (index, sub) in subs.iter().enumerate() {
        // The scan returns only paths beneath `base`, so the prefix always strips.
        let rel = sub.strip_prefix(base).unwrap_or(sub);
        let rel_text = rel.components().map(|part| part.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/");
        let score = score(prompt, &rel_text.to_lowercase(), sub);
        let rel_len = rel.to_string_lossy().encode_utf16().count();
        let better = best.is_none_or(|(_, top, len)| score > top || (score == top && rel_len < len));
        if score > 0 && better {
            best = Some((index, score, rel_len));
        }
    }
    best.map(|(index, _, _)| index)
}

fn score(prompt: &str, rel: &str, sub: &Path) -> u8 {
    if !rel.is_empty() && prompt.contains(rel) {
        return PATH_SCORE;
    }
    let name = sub.file_name().map(|name| name.to_string_lossy().to_lowercase()).unwrap_or_default();
    if name.encode_utf16().count() >= MIN_NAME_UTF16 && contains_word(prompt, &name) {
        NAME_SCORE
    } else {
        0
    }
}

/// Whether `word` occurs in `text` with a JavaScript `\b` on each side: the word-ness ([A-Za-z0-9_]) of the
/// characters either side of each edge differs.
fn contains_word(text: &str, word: &str) -> bool {
    let (Some(first), Some(last)) = (word.chars().next(), word.chars().last()) else {
        return false;
    };
    text.char_indices().any(|(start, _)| {
        let end = start + word.len();
        text[start..].starts_with(word)
            && is_word(text[..start].chars().last()) != is_word(Some(first))
            && is_word(Some(last)) != is_word(text[end..].chars().next())
    })
}

fn is_word(c: Option<char>) -> bool {
    c.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
}
