// codechi:test zut
use crate::discover::IndexAnswer;

#[test]
fn each_answer_shows_its_own_words() {
    let rows = [
        (IndexAnswer::Indexed, "indexed"),
        (IndexAnswer::OutsideRoot, "outside the project root"),
        (IndexAnswer::Missing, "no file at this path"),
        (IndexAnswer::NotAFile, "not a file"),
        (IndexAnswer::Excluded, "excluded by the project's exclude patterns"),
        (
            IndexAnswer::Ignored,
            "ignored by discovery (.gitignore, .cctingignore, a built-in default, a .git or index folder, a folder \
             already walked under another path, or not listed by git)",
        ),
        (IndexAnswer::NotSource, "not a language Ting parses"),
    ];
    for (answer, expected) in rows {
        assert_eq!(answer.to_string(), expected, "{answer:?}");
    }
}
