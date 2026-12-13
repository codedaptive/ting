//! One row of commander's help: a term and its wrapped description.

use super::help_width::HELP_WIDTH;
use super::wrap_words::wrap_words;

/// The row "  " + `term` padded to `term_width` + "  " + `description`, as commander lays it out at width 80 for
/// the term widths the program help uses. The description is wrapped on spaces into lines of at most
/// 80 - (`term_width` + 4) characters; a word longer than that stays whole on its own line. Continuation lines are
/// indented `term_width` + 4 spaces, and every line ends in "\n". This is not a general port of commander's
/// wrapping: commander skips wrapping when the description box falls below a minimum width, which these widths
/// never reach.
pub fn commander_help_item(term: &str, term_width: usize, description: &str) -> String {
    let indent = term_width + 4;
    let lines = wrap_words(description, HELP_WIDTH.saturating_sub(indent));
    format!("  {term:<term_width$}  {}\n", lines.join(&format!("\n{}", " ".repeat(indent))))
}
