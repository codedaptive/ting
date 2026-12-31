// codechi:test rit
//! The format `--format` picks, `--max-depth` on the tree and `--no-metadata`; every listing ends blank.

use super::render_files;
use crate::nav_commands::support::NavArgs;
use ::cli_support::UNICODE_GLYPHS as G;
use ::shared::Language;
use ::tool_support::project::test_project::file_record;

#[test]
fn render_files_lists_in_the_format_asked() {
    let records = [file_record("src/a.ts", Language::Typescript, 2), file_record("lib/c.py", Language::Python, 3)];
    let files: Vec<_> = records.iter().collect();
    let (b, l, p) = (G.tree_branch, G.tree_last, G.tree_pipe);
    let tree = format!("\nProject Structure (2 files):\n\n{b}lib\n{p}{l}c.py\n{l}src\n    {l}a.ts\n\n");
    let rows: [(&[(&str, &str)], String); 5] = [
        (&[("--format", "flat"), ("--no-metadata", "true")], "\nFiles (2):\n\n  lib/c.py\n  src/a.ts\n\n".into()),
        (
            &[("--format", "grouped")],
            "\nFiles by Language (2 total):\n\ntypescript (1):\n  src/a.ts (2 symbols)\n\n\
             python (1):\n  lib/c.py (3 symbols)\n\n\n"
                .into(),
        ),
        (&[("--no-metadata", "true")], tree.clone()),
        (&[("--format", "xml"), ("--no-metadata", "true")], tree),
        (
            &[("--no-metadata", "true"), ("--max-depth", "1")],
            format!("\nProject Structure (2 files):\n\n{b}lib\n{l}src\n\n"),
        ),
    ];
    for (options, expected) in rows {
        let args = NavArgs {
            options: options.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
            positionals: Vec::new(),
        };
        let mut out = Vec::new();
        render_files(&files, &args, &G, &mut out).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), expected, "{options:?}");
    }
}
