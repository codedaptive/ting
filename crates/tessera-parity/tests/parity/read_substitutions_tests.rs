use crate::read_substitutions::read_substitutions;

fn reads_token_tab_literal_lines_longest_literal_first() {
    let subs = read_substitutions("<WORK>\t/w\n<ROOT>\t/w/repo\n");
    assert_eq!(
        subs,
        vec![
            ("/w/repo".to_string(), "<ROOT>".to_string()),
            ("/w".to_string(), "<WORK>".to_string())
        ]
    );
}

fn skips_blank_lines_comments_and_empty_literals() {
    let subs = read_substitutions("# comment\n\n<HOME>\t\n<ROOT>\t/r\nno-tab-here\n");
    assert_eq!(subs, vec![("/r".to_string(), "<ROOT>".to_string())]);
}

case_table! {
    reads_token_tab_literal_lines_longest_literal_first,
    skips_blank_lines_comments_and_empty_literals,
}
