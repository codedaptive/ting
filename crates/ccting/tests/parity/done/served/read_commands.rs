//! Parses commands.tsv.
use super::{CommandClass, CommandRow};

/// The rows of `text`, in order: eight tab-separated cells `id word class args stdin expect site reason`, with `-`
/// for an empty cell (no arguments, or `None`); lines starting `#` and blank lines are skipped. Args are split on
/// single spaces. An Err names the 1-based line: another cell count, a class other than `same`, `exit`, `fresh` or
/// `not-run`, an id that is not `[a-z0-9-]+` or starts with `-`, an id already used, a site that is not
/// `<path>:<positive line>`, or no reason on an `exit`, `fresh` or `not-run` row.
pub fn read_commands(text: &str) -> Result<Vec<CommandRow>, String> {
    let mut rows: Vec<CommandRow> = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let row = read_row(line).map_err(|why| format!("line {}: {why}", index + 1))?;
        if rows.iter().any(|seen| seen.id == row.id) {
            return Err(format!("line {}: duplicate id `{}`", index + 1, row.id));
        }
        rows.push(row);
    }
    Ok(rows)
}

/// One row's cells, checked.
fn read_row(line: &str) -> Result<CommandRow, String> {
    let cells: Vec<&str> = line.split('\t').collect();
    let [id, word, class, args, stdin, expect, site, reason] = cells[..] else {
        return Err(format!("{} tab-separated cells, want 8: {line}", cells.len()));
    };
    let class_of = match class {
        "same" => CommandClass::Same,
        "exit" => CommandClass::Exit,
        "fresh" => CommandClass::Fresh,
        "not-run" => CommandClass::NotRun,
        other => return Err(format!("unknown class `{other}`, want same, exit, fresh or not-run")),
    };
    let id_chars = id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if id.is_empty() || id.starts_with('-') || !id_chars {
        return Err(format!("id `{id}` is not [a-z0-9-]+ starting with a letter or digit"));
    }
    if !is_site(site) {
        return Err(format!("site `{site}` is not <path>:<positive line>"));
    }
    let reason = cell(reason);
    if class_of != CommandClass::Same && reason.is_none() {
        return Err(format!("class `{class}` needs a reason"));
    }
    Ok(CommandRow {
        id: id.to_string(),
        word: word.to_string(),
        class: class_of,
        args: cell(args).map_or_else(Vec::new, |args| args.split(' ').map(str::to_string).collect()),
        stdin: cell(stdin),
        expect: cell(expect),
        site: site.to_string(),
        reason,
    })
}

/// `None` for `-`, else the cell.
fn cell(text: &str) -> Option<String> {
    (text != "-").then(|| text.to_string())
}

/// Whether `site` is a non-empty path, `:`, then a line number above 0 in decimal digits.
fn is_site(site: &str) -> bool {
    site.rsplit_once(':').is_some_and(|(path, line)| {
        let digits = !line.is_empty() && line.bytes().all(|b| b.is_ascii_digit());
        !path.is_empty() && digits && !line.trim_start_matches('0').is_empty()
    })
}
