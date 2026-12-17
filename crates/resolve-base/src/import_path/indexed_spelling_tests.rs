// codechi:test zut
//! `indexed_spelling`: a path as the index keys its files.

use super::indexed_spelling::indexed_spelling;
use ::shared::Language;

#[test]
fn folds_double_slashes_and_dot_segments_for_es_modules() {
    assert_eq!(
        indexed_spelling("src/widgets/Chart//index.tsx", Language::Typescript),
        "src/widgets/Chart/index.tsx"
    );
    assert_eq!(
        indexed_spelling("src/widgets/./Chart/index.tsx", Language::Tsx),
        "src/widgets/Chart/index.tsx"
    );
    assert_eq!(
        indexed_spelling("src/a/../b.ts", Language::Javascript),
        "src/b.ts"
    );
}

#[test]
fn leaves_a_clean_path_and_other_languages_alone() {
    assert_eq!(
        indexed_spelling("src/a.ts", Language::Typescript),
        "src/a.ts"
    );
    assert_eq!(indexed_spelling("a/../b.h", Language::C), "a/../b.h");
}

#[test]
fn a_trailing_slash_still_names_a_folder() {
    assert_eq!(
        indexed_spelling("src/./Chart/", Language::Tsx),
        "src/Chart/"
    );
    assert_eq!(indexed_spelling("src/Chart/", Language::Tsx), "src/Chart/");
}
