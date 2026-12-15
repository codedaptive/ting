//! `render_files`: the text listing of the `files` command (`codegraph.ts:2060-2087` at `4fdda779`).

use cli_nav_support::{js_parse_int, NavArgs};
use super::print_file_list::print_file_list;
use super::print_file_tree::print_file_tree;
use ::cli_support_terminal::Glyphs;
use ::shared_model::FileRecord;
use std::io::{self, Write};

/// `files` in the `--format` asked: `flat`, `grouped`, or the tree for any other or none, the tree cut at a set
/// `--max-depth` (`parseInt`'s); metadata unless `--no-metadata`. Ends with a blank line.
pub(super) fn render_files(
    files: &[&FileRecord],
    options: &NavArgs,
    glyphs: &Glyphs,
    out: &mut dyn Write,
) -> io::Result<()> {
    let c = &glyphs.colors;
    let metadata = !options.options.contains_key("--no-metadata");
    match options
        .options
        .get("--format")
        .map(String::as_str)
        .unwrap_or("tree")
    {
        "flat" => print_file_list(files, false, metadata, glyphs, out)?,
        "grouped" => print_file_list(files, true, metadata, glyphs, out)?,
        _ => {
            // The bold span includes both newlines (`codegraph.ts:2086` at `4fdda779`).
            writeln!(
                out,
                "{}",
                c.paint(
                    c.bold,
                    &format!("\nProject Structure ({} files):\n", files.len())
                )
            )?;
            print_file_tree(
                files,
                metadata,
                options
                    .options
                    .get("--max-depth")
                    .filter(|depth| !depth.is_empty())
                    .map(|depth| js_parse_int(depth)),
                glyphs,
                out,
            )?;
        }
    }
    writeln!(out)
}
