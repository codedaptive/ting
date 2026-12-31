// codechi:test zut
use super::explore_blast_file_list::explore_blast_file_list;

#[test]
fn files_are_listed_in_order_in_backticks_up_to_the_cap() {
    let (a, b, c) = (
        "src/a.ts".to_string(),
        "src/b.ts".to_string(),
        "src/c.ts".to_string(),
    );
    let files = [&a, &b, &c];
    assert_eq!(explore_blast_file_list(&files, 2), "`src/a.ts`, `src/b.ts`");
    assert_eq!(explore_blast_file_list(&files, 0), "");
}
