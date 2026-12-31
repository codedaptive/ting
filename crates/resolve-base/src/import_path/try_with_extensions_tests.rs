// codechi:test zit
//! `try_with_extensions`: the file a base path names.

use super::test_fixture::project;
use super::try_with_extensions::try_with_extensions;
use ::shared::Language;

#[test]
fn the_first_suffix_in_language_order_wins() {
    let ctx = project(&["a/x.ts", "a/x.js", "a/x/index.ts"], &[]);
    assert_eq!(
        try_with_extensions("a/x", Language::Typescript, &ctx).as_deref(),
        Some("a/x.ts")
    );
    assert_eq!(
        try_with_extensions("a/x", Language::Javascript, &ctx).as_deref(),
        Some("a/x.js")
    );
}

#[test]
fn a_directory_resolves_to_its_index_and_a_written_extension_to_itself() {
    let ctx = project(&["a/dir/index.tsx", "a/y.json"], &[]);
    assert_eq!(
        try_with_extensions("a/dir", Language::Tsx, &ctx).as_deref(),
        Some("a/dir/index.tsx")
    );
    assert_eq!(
        try_with_extensions("a/y.json", Language::Typescript, &ctx).as_deref(),
        Some("a/y.json")
    );
}

#[test]
fn an_emitted_extension_stands_for_its_source_and_a_miss_is_none() {
    let ctx = project(&["a/x.ts"], &[]);
    assert_eq!(
        try_with_extensions("a/x.js", Language::Typescript, &ctx).as_deref(),
        Some("a/x.ts")
    );
    assert_eq!(
        try_with_extensions("a/none", Language::Typescript, &ctx),
        None
    );
}

#[test]
fn an_odd_spelling_is_read_as_the_index_keys_it() {
    let ctx = project(&["src/widgets/Chart/index.tsx"], &[]);
    assert_eq!(
        try_with_extensions("src/widgets/./Chart/", Language::Tsx, &ctx).as_deref(),
        Some("src/widgets/Chart/index.tsx")
    );
}
