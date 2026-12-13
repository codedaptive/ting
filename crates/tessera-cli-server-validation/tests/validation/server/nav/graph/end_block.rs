use super::*;

/// The end block after the last blank line (rules 45 and 53): completeness for callers and
/// impact, none for callees, followed by stale lines and one or more uncolored index lines.
pub(super) fn end_block<'a>(command: &str, out: &'a str) -> Result<(usize, &'a str), String> {
    let start = out.rfind("\n\n").ok_or("no blank line before the end block")? + 2;
    let block = &out[start..];
    let lines: Vec<&str> = block
        .strip_suffix('\n')
        .ok_or("the end block does not end with a newline")?
        .split('\n')
        .collect();
    let first = usize::from(command != "callees");
    if first == 1 && !(lines[0] == "Complete." || lines[0].starts_with("May be missing edges: ")) {
        return Err(format!("{:?} is not a completeness line", lines[0]));
    }
    let stale = lines[first..].iter().take_while(|line| line.starts_with("Stale: ")).count();
    let index = &lines[first + stale..];
    if index.is_empty() || !index.iter().all(|line| is_index_line(line)) {
        return Err(format!("{index:?} are not one or more Index lines"));
    }
    if block.contains('\x1b') {
        return Err("the end block is colored".into());
    }
    Ok((start, block))
}

/// `Index: <revision> write <count>`: a revision (`no revision` when none is recorded) and a decimal count.
fn is_index_line(line: &str) -> bool {
    line.strip_prefix("Index: ")
        .and_then(|rest| rest.rsplit_once(" write "))
        .is_some_and(|(revision, count)| !revision.is_empty() && !count.is_empty() && count.bytes().all(|b| b.is_ascii_digit()))
}

/// The text before the end block, ending in one newline. Compare whole answers through `with_end`.
pub(super) fn fork_text(command: &str, out: &str) -> String {
    match end_block(command, out) {
        Ok((start, _)) => out[..start - 1].to_string(),
        Err(why) => panic!("{command}: {why}: {out:?}"),
    }
}

/// The fork's text, one blank line and the validated end block carried by `out`.
/// An invalid block gives a reason in place of the answer, so the comparison fails.
pub(super) fn with_end(command: &str, fork: &str, out: &str) -> String {
    match end_block(command, out) {
        Ok((_, block)) => format!("{}\n\n{block}", fork.trim_end_matches('\n')),
        Err(why) => format!("<{command} answer without its end block: {why}>"),
    }
}

/// The run `got` should have been for the fork's text answer `fork`: status 0, `fork` with its end block
/// (`with_end`), nothing on stderr.
pub(super) fn answered(command: &str, fork: &str, got: &Outcome) -> Outcome {
    Outcome { code: 0, out: with_end(command, fork, &got.out), err: String::new() }
}
