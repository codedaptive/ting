//! `format_files_tree`: `files` as a directory tree.

use std::collections::HashMap;

use ::shared_text::locale_compare;
use ::shared_model::FileRecord;

/// One entry of the tree: a directory, a file, or (when a path is both) both.
#[derive(Default)]
struct Entry {
    name: String,
    /// Children in the order first met, and where each name is among them.
    children: Vec<Entry>,
    index: HashMap<String, usize>,
    /// `(language, symbols)` when a file ends here.
    file: Option<(&'static str, u32)>,
}

/// The fork's `formatFilesTree`: a count heading, then the files' paths as a tree drawn with `├── `, `└── ` and
/// `│   `, directories before files at each level and each group by name using shared `locale_compare`, a file
/// with its language and symbol count unless `include_metadata` is off. With `max_depth`, entries deeper than it
/// (the top level is depth 1) are left out; NaN leaves nothing out, as in the fork.
pub fn format_files_tree(
    files: &[&FileRecord],
    include_metadata: bool,
    max_depth: Option<f64>,
) -> String {
    let mut root = Entry::default();
    for file in files {
        let parts: Vec<&str> = file.path.split('/').collect();
        let mut current = &mut root;
        for (i, part) in parts.iter().enumerate() {
            if part.is_empty() {
                continue;
            }
            let at = match current.index.get(*part) {
                Some(&at) => at,
                None => {
                    current
                        .index
                        .insert(part.to_string(), current.children.len());
                    current.children.push(Entry {
                        name: part.to_string(),
                        ..Entry::default()
                    });
                    current.children.len() - 1
                }
            };
            current = &mut current.children[at];
            if i == parts.len() - 1 {
                current.file = Some((file.language.as_str(), file.node_count));
            }
        }
    }
    let mut lines = vec![
        format!("**Project Structure ({} files)**", files.len()),
        String::new(),
    ];
    render(&root, "", true, 0, include_metadata, max_depth, &mut lines);
    lines.join("\n")
}

/// The fork's `renderNode`.
fn render(
    entry: &Entry,
    prefix: &str,
    is_last: bool,
    depth: u32,
    include_metadata: bool,
    max_depth: Option<f64>,
    lines: &mut Vec<String>,
) {
    if max_depth.is_some_and(|max| f64::from(depth) > max) {
        return;
    }
    let (connector, child_prefix) = if is_last {
        ("└── ", "    ")
    } else {
        ("├── ", "│   ")
    };
    if !entry.name.is_empty() {
        let mut line = format!("{prefix}{connector}{}", entry.name);
        if let (Some((language, symbols)), true) = (entry.file, include_metadata) {
            line.push_str(&format!(" ({language}, {symbols} symbols)"));
        }
        lines.push(line);
    }
    let is_dir = |e: &Entry| !e.children.is_empty() && e.file.is_none();
    let mut children: Vec<&Entry> = entry.children.iter().collect();
    children.sort_by(|a, b| {
        is_dir(b)
            .cmp(&is_dir(a))
            .then_with(|| locale_compare(&a.name, &b.name))
    });
    let next_prefix = if entry.name.is_empty() {
        prefix.to_string()
    } else {
        format!("{prefix}{child_prefix}")
    };
    let last = children.len().saturating_sub(1);
    for (i, child) in children.into_iter().enumerate() {
        render(
            child,
            &next_prefix,
            i == last,
            depth + 1,
            include_metadata,
            max_depth,
            lines,
        );
    }
}
