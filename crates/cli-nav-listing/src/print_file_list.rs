//! The CLI's flat and language-grouped file lists.

use ::cli_support_terminal::Glyphs;
use ::shared_text::locale_compare;
use ::shared_model::FileRecord;
use std::io::{self, Write};

/// Prints a flat list or stable language groups with the fork's colour spans
/// (`codegraph.ts:2035-2063` at `4fdda779`); the metadata's preceding space stays plain.
pub(crate) fn print_file_list(
    files: &[&FileRecord],
    grouped: bool,
    metadata: bool,
    glyphs: &Glyphs,
    out: &mut dyn Write,
) -> io::Result<()> {
    let c = &glyphs.colors;
    let mut groups: Vec<(&str, Vec<&FileRecord>)> = Vec::new();
    if grouped {
        writeln!(
            out,
            "{}",
            c.paint(c.bold, &format!("\nFiles by Language ({} total):\n", files.len()))
        )?;
        for &file in files {
            let language = file.language.as_str();
            match groups.iter_mut().find(|(name, _)| *name == language) {
                Some((_, members)) => members.push(file),
                None => groups.push((language, vec![file])),
            }
        }
        groups.sort_by(|a, b| b.1.len().cmp(&a.1.len()));
    } else {
        writeln!(out, "{}", c.paint(c.bold, &format!("\nFiles ({}):\n", files.len())))?;
        groups.push(("", files.to_vec()));
    }
    for (language, mut members) in groups {
        if grouped {
            writeln!(
                out,
                "{}",
                c.paint(c.cyan, &format!("{language} ({}):", members.len()))
            )?;
        }
        members.sort_by(|a, b| locale_compare(&a.path, &b.path));
        for file in members {
            write!(out, "  {}", file.path)?;
            if metadata {
                if grouped {
                    write!(out, " {}", c.paint(c.dim, &format!("({} symbols)", file.node_count)))?;
                } else {
                    write!(
                        out,
                        " {}",
                        c.paint(c.dim, &format!("({}, {} symbols)", file.language.as_str(), file.node_count))
                    )?;
                }
            }
            writeln!(out)?;
        }
        if grouped {
            writeln!(out)?;
        }
    }
    Ok(())
}
