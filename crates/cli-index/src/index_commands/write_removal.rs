use ::builder::RemoveAnswer;
use ::cli_support::Glyphs;
use ::index::remove_git_sync_hook_vcs;
use ::index::DEFAULT_SYNC_HOOKS;
use ::repo_state::GitVcs;
use std::io::{self, Write};
use std::path::Path;

pub(super) fn write_removal(
    root: &Path, answer: &RemoveAnswer, g: &Glyphs, out: &mut dyn Write,
) -> io::Result<()> {
    let c = &g.colors;
    for name in &answer.kept {
        let reason = answer.kept_reasons.get(name).map_or("", String::as_str);
        writeln!(out, "{} Kept {name} ({reason})", c.paint(c.yellow, g.warn))?;
    }
    for name in &answer.unlinked {
        writeln!(out, "{} Removed the link {name}; its target was left in place", c.paint(c.blue, g.info))?;
    }
    if !answer.removed {
        return writeln!(out, "{} Ting is not initialized in {}", c.paint(c.yellow, g.warn), root.display());
    }
    write_removed_hooks(root, g, out)?;
    let ok = c.paint(c.green, g.ok);
    if answer.kept.is_empty() {
        writeln!(out, "{ok} Removed Ting from {}", root.display())
    } else {
        writeln!(out, "{ok} Removed Ting's files from {}; the kept entries stay", root.display())
    }
}

fn write_removed_hooks(root: &Path, g: &Glyphs, out: &mut dyn Write) -> io::Result<()> {
    let c = &g.colors;
    let removed = remove_git_sync_hook_vcs(&GitVcs::default(), root, &DEFAULT_SYNC_HOOKS);
    if !removed.installed.is_empty() {
        let names = removed.installed.iter().map(|h| h.as_str()).collect::<Vec<_>>().join(", ");
        let plural = if removed.installed.len() > 1 { "s" } else { "" };
        writeln!(out, "{} Removed git {names} sync hook{plural}", c.paint(c.blue, g.info))?;
    }
    Ok(())
}
