//! The CLI's glyph-aware directory tree, without Markdown framing.

use ::cli_support_terminal::Glyphs;
use ::shared_text::locale_compare;
use ::shared_model::FileRecord;
use std::io::{self, Write};

#[derive(Default)]
struct Entry<'a> {
    name: &'a str,
    children: Vec<Entry<'a>>,
    file: Option<&'a FileRecord>,
}

/// Prints directories before files, keeping the fork's depth comparison (NaN skips nothing).
pub(crate) fn print_file_tree(
    files: &[&FileRecord],
    metadata: bool,
    max_depth: Option<f64>,
    glyphs: &Glyphs,
    out: &mut dyn Write,
) -> io::Result<()> {
    let mut root = Entry::default();
    for file in files {
        let mut current = &mut root;
        let parts: Vec<&str> = file.path.split('/').collect();
        for (i, part) in parts.iter().enumerate() {
            if part.is_empty() {
                continue;
            }
            let index = match current
                .children
                .iter()
                .position(|child| child.name == *part)
            {
                Some(index) => index,
                None => {
                    current.children.push(Entry {
                        name: part,
                        ..Entry::default()
                    });
                    current.children.len() - 1
                }
            };
            current = &mut current.children[index];
            if i + 1 == parts.len() {
                current.file = Some(file);
            }
        }
    }
    render(&root, "", true, 0.0, metadata, max_depth, glyphs, out)
}

fn render(
    entry: &Entry<'_>,
    prefix: &str,
    last: bool,
    depth: f64,
    metadata: bool,
    max_depth: Option<f64>,
    glyphs: &Glyphs,
    out: &mut dyn Write,
) -> io::Result<()> {
    if max_depth.is_some_and(|max| depth > max) {
        return Ok(());
    }
    let (connector, pipe) = if last {
        (glyphs.tree_last, "    ")
    } else {
        (glyphs.tree_branch, glyphs.tree_pipe)
    };
    if !entry.name.is_empty() {
        write!(out, "{prefix}{connector}{}", entry.name)?;
        if let (Some(file), true) = (entry.file, metadata) {
            let c = &glyphs.colors;
            // The fork dims the leading space too (`codegraph.ts:2175` at `4fdda779`).
            write!(
                out,
                "{}",
                c.paint(c.dim, &format!(" ({}, {} symbols)", file.language.as_str(), file.node_count))
            )?;
        }
        writeln!(out)?;
    }
    let is_directory = |entry: &Entry<'_>| !entry.children.is_empty() && entry.file.is_none();
    let mut children: Vec<&Entry<'_>> = entry.children.iter().collect();
    children.sort_by(|a, b| {
        is_directory(b)
            .cmp(&is_directory(a))
            .then_with(|| locale_compare(a.name, b.name))
    });
    let next_prefix = if entry.name.is_empty() {
        prefix.to_string()
    } else {
        format!("{prefix}{pipe}")
    };
    for (i, child) in children.iter().enumerate() {
        render(
            child,
            &next_prefix,
            i + 1 == children.len(),
            depth + 1.0,
            metadata,
            max_depth,
            glyphs,
            out,
        )?;
    }
    Ok(())
}
