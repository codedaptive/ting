// codechi:test zit
//! `PathRelevanceQuery::score`.

use crate::search::scoring::PathRelevanceQuery;

#[test]
fn scores_basename_then_directory_or_else_full_path() {
    let q = PathRelevanceQuery::new("auth handler", None);
    // auth: directory +5; handler: basename +10 and, the directory lacking it, full path +3.
    assert_eq!(q.score("src/auth/login_handler.go", false), 18);
    // A root-level file's directory is `.`.
    assert_eq!(
        PathRelevanceQuery::new("handler", None).score("handler.go", false),
        13
    );
}

#[test]
fn docks_test_files_unless_the_query_is_about_tests() {
    assert_eq!(
        PathRelevanceQuery::new("zzz", None).score("src/foo.test.ts", false),
        -15
    );
    // `test` itself scores: basename +10, full path +3; no penalty for a test query.
    assert_eq!(
        PathRelevanceQuery::new("zzz test", None).score("src/foo.test.ts", false),
        13
    );
    assert_eq!(
        PathRelevanceQuery::new("zzz test", None).score("src/foo.test.ts", true),
        -2
    );
}
