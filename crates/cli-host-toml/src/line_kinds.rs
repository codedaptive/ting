//! `line_kinds`: the one rule for which lines of TOML text are headers, plain lines or part of a value.

use super::line_kind::LineKind;
use super::value_lines::value_lines;

/// One `LineKind` per line: `Value` for a line inside a multi-line value (as `value_lines` reads them), else
/// `Header` when it starts with `[` after trimming, else `Plain`.
pub(crate) fn line_kinds<'a>(lines: impl IntoIterator<Item = &'a str> + Clone) -> Vec<LineKind> {
    lines
        .clone()
        .into_iter()
        .zip(value_lines(lines))
        .map(|(line, in_value)| match (in_value, line.trim_start().starts_with('[')) {
            (true, _) => LineKind::Value,
            (false, true) => LineKind::Header,
            (false, false) => LineKind::Plain,
        })
        .collect()
}
