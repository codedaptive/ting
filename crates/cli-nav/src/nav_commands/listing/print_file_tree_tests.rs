// codechi:test rit
//! The fork's `printFileTree` (`codegraph.ts:2132-2180` at `4fdda779`): directories before files, each in `localeCompare` order;
//! the root unprinted at depth 0; an entry deeper than `maxDepth` skipped with what is under it (a NaN maximum
//! skips nothing, `depth > NaN` being false); the last child's children indented four spaces.

use super::print_file_tree;
use ::cli_support::{Glyphs, ANSI_COLORS, ASCII_GLYPHS, UNICODE_GLYPHS};

#[test]
fn color_tree_paints_the_metadata_including_its_leading_space() {
    let g = Glyphs { colors: ANSI_COLORS, ..UNICODE_GLYPHS };
    let records = [file_record("a.py", Language::Python, 1)];
    let mut out = Vec::new();
    print_file_tree(&[&records[0]], true, None, &g, &mut out).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), format!("{}a.py\x1b[2m (python, 1 symbols)\x1b[0m\n", g.tree_last));
}
use ::shared::{FileRecord, Language};
use ::tool_support::project::test_project::file_record;

fn records() -> Vec<FileRecord> {
    vec![
        file_record("src/util.ts", Language::Typescript, 2),
        file_record("Zeta.ts", Language::Typescript, 1),
        file_record("src/deep/inner.ts", Language::Typescript, 3),
        file_record("apple.ts", Language::Typescript, 0),
        file_record("lib/a.py", Language::Python, 4),
    ]
}

fn print(metadata: bool, max_depth: Option<f64>, glyphs: &Glyphs) -> String {
    let records = records();
    let files: Vec<&FileRecord> = records.iter().collect();
    let mut out = Vec::new();
    print_file_tree(&files, metadata, max_depth, glyphs, &mut out).unwrap();
    String::from_utf8(out).unwrap()
}

fn full(g: &Glyphs) -> String {
    let (b, l, p) = (g.tree_branch, g.tree_last, g.tree_pipe);
    format!(
        "{b}lib\n{p}{l}a.py (python, 4 symbols)\n\
         {b}src\n{p}{b}deep\n{p}{p}{l}inner.ts (typescript, 3 symbols)\n{p}{l}util.ts (typescript, 2 symbols)\n\
         {b}apple.ts (typescript, 0 symbols)\n{l}Zeta.ts (typescript, 1 symbols)\n"
    )
}

#[test]
fn directories_come_first_then_files_each_in_locale_order() {
    assert_eq!(print(true, None, &UNICODE_GLYPHS), full(&UNICODE_GLYPHS));
    assert_eq!(print(true, None, &ASCII_GLYPHS), full(&ASCII_GLYPHS));
}

#[test]
fn without_metadata_only_names_print() {
    let g = &UNICODE_GLYPHS;
    let (b, l, p) = (g.tree_branch, g.tree_last, g.tree_pipe);
    assert_eq!(
        print(false, None, g),
        format!("{b}lib\n{p}{l}a.py\n{b}src\n{p}{b}deep\n{p}{p}{l}inner.ts\n{p}{l}util.ts\n{b}apple.ts\n{l}Zeta.ts\n")
    );
}

#[test]
fn the_last_entrys_children_are_indented_four_spaces() {
    let records = [file_record("lib/a.py", Language::Python, 1)];
    let files: Vec<&FileRecord> = records.iter().collect();
    let mut out = Vec::new();
    print_file_tree(&files, true, None, &UNICODE_GLYPHS, &mut out).unwrap();
    let l = UNICODE_GLYPHS.tree_last;
    assert_eq!(String::from_utf8(out).unwrap(), format!("{l}lib\n    {l}a.py (python, 1 symbols)\n"));
}

#[test]
fn a_maximum_depth_skips_deeper_entries_and_nan_skips_none() {
    let g = &UNICODE_GLYPHS;
    let (b, l, p) = (g.tree_branch, g.tree_last, g.tree_pipe);
    assert_eq!(
        print(true, Some(1.0), g),
        format!("{b}lib\n{b}src\n{b}apple.ts (typescript, 0 symbols)\n{l}Zeta.ts (typescript, 1 symbols)\n")
    );
    assert_eq!(
        print(true, Some(2.0), g),
        format!(
            "{b}lib\n{p}{l}a.py (python, 4 symbols)\n{b}src\n{p}{b}deep\n{p}{l}util.ts (typescript, 2 symbols)\n\
             {b}apple.ts (typescript, 0 symbols)\n{l}Zeta.ts (typescript, 1 symbols)\n"
        )
    );
    assert_eq!(print(true, Some(0.0), g), "");
    assert_eq!(print(true, Some(-3.0), g), "");
    assert_eq!(print(true, Some(f64::NAN), g), full(g));
    assert_eq!(print(true, Some(f64::INFINITY), g), full(g));
}
