use ::tool_support::folder::PARTIAL_INDEX_SIGN;
use std::io::Write;
use std::iter::{self, Peekable};

pub fn write_signed_answer(
    answer: &str,
    signed: bool,
    json: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> std::io::Result<()> {
    if !signed {
        return out.write_all(answer.as_bytes());
    }
    if json {
        out.write_all(answer.as_bytes())?;
        return writeln!(err, "{PARTIAL_INDEX_SIGN}");
    }
    match index_block_start(answer) {
        Some(start) => {
            let (before, block) = answer.split_at(start);
            let sep = if before.is_empty() || before.ends_with("\n\n") {
                ""
            } else {
                "\n"
            };
            write!(out, "{before}{sep}{PARTIAL_INDEX_SIGN}\n\n{block}")
        }
        None => {
            let sep = match answer {
                "" => "",
                text if text.ends_with('\n') => "\n",
                _ => "\n\n",
            };
            writeln!(out, "{answer}{sep}{PARTIAL_INDEX_SIGN}")
        }
    }
}

fn index_block_start(text: &str) -> Option<usize> {
    let body = text.strip_suffix('\n').unwrap_or(text);
    let mut lines = body.split('\n').rev().peekable();
    let index = take_lines(&mut lines, usize::MAX, is_index_line);
    if index == 0 {
        return None;
    }
    let folder = take_lines(&mut lines, 1, |line| line.starts_with("Folder: "));
    let stale = take_lines(&mut lines, usize::MAX, |line| line.starts_with("Stale: "));
    Some(body.len() + 1 - index - folder - stale)
}

fn take_lines<'a, I: Iterator<Item = &'a str>>(
    lines: &mut Peekable<I>,
    limit: usize,
    matches: impl Fn(&str) -> bool,
) -> usize {
    iter::from_fn(|| lines.next_if(|&line| matches(line)))
        .take(limit)
        .map(|line| line.len() + 1)
        .sum()
}

fn is_index_line(line: &str) -> bool {
    line.strip_prefix("Index: ")
        .and_then(|rest| rest.rsplit_once(" write "))
        .is_some_and(|(_, write)| !write.is_empty() && write.bytes().all(|b| b.is_ascii_digit()))
}
