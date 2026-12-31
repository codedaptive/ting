// codechi:test zit
//! Adding the parameters a bracket group declares.

use super::collect_parameters::collect_parameters;
use super::declared_parameters::DeclaredParameters;

fn read(text: &str, last_word: bool) -> Vec<(String, Option<String>)> {
    let mut names = DeclaredParameters::new();
    collect_parameters(text, text.find(['<', '[']).unwrap(), &mut names, last_word);
    names.into_iter().collect()
}

fn plain(names: &[&str]) -> Vec<(String, Option<String>)> {
    names.iter().map(|n| (n.to_string(), None)).collect()
}

#[test]
fn angle_and_square_lists() {
    assert_eq!(read("<T, U: Display>", false), plain(&["T", "U"]));
    assert_eq!(read("[F[_]: Monad, A]", false), plain(&["A", "F"]));
}

#[test]
fn annotations_variance_and_keywords_are_skipped() {
    assert_eq!(
        read("<@NonNull T, out U, reified R>", false),
        plain(&["R", "T", "U"])
    );
    assert_eq!(read("[@sp(Int, Long) A, +B]", false), plain(&["A", "B"]));
}

#[test]
fn a_parameter_list_spread_over_lines() {
    assert_eq!(
        read("[\n    A,\n    B,\n    X\n  ](implicit a: A)", false),
        plain(&["A", "B", "X"])
    );
}

#[test]
fn an_unclosed_list_adds_nothing() {
    assert!(read("<T, U", false).is_empty());
}

#[test]
fn the_first_reading_of_a_name_wins() {
    assert_eq!(read("<T, T>", false), plain(&["T"]));
}

#[test]
fn a_cpp_head_names_the_last_word_and_keeps_the_default() {
    let got = read(
        "<typename T, class U = Foo, int N = 0, std::integral V>",
        true,
    );
    let want: Vec<(String, Option<String>)> = vec![
        ("N".into(), Some("0".into())),
        ("T".into(), None),
        ("U".into(), Some("Foo".into())),
        ("V".into(), None),
    ];
    assert_eq!(got, want);
}
