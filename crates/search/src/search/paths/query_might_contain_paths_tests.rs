// codechi:test zut
//! `query_might_contain_paths`: the fork's `__tests__/query-paths.test.ts` (the cheap pre-gate).

use crate::search::paths::query_might_contain_paths;

#[test]
fn fires_on_slashes_and_dotted_basenames() {
    assert!(query_might_contain_paths("look at src/lib/chat-manager.ts"));
    assert!(query_might_contain_paths("look at chat-manager.ts please"));
    assert!(query_might_contain_paths("a\\b"));
}

#[test]
fn stays_quiet_on_plain_prose_and_class_method_spans() {
    assert!(!query_might_contain_paths(
        "how does the scroll pinning work"
    ));
    // `.isPackaged` is 10 characters: past the 8-character extension cap.
    assert!(!query_might_contain_paths("what reads app.isPackaged here"));
}

#[test]
fn reads_the_extension_tail_up_to_8_characters_before_a_delimiter() {
    assert!(query_might_contain_paths("see a.abcdefgh"));
    assert!(!query_might_contain_paths("see a.abcdefghi"));
    assert!(query_might_contain_paths("(see a.rs)"));
    assert!(query_might_contain_paths("see a.rs: here"));
    assert!(!query_might_contain_paths("see a.rs- here"));
    assert!(!query_might_contain_paths("version 1.2"));
}

#[test]
fn fires_on_extension_less_kebab_basenames() {
    assert!(query_might_contain_paths(
        "background-image-table Source column"
    ));
    assert!(query_might_contain_paths(
        "the `library-page-layout` wrapper"
    ));
    assert!(query_might_contain_paths("usage, add-to-training-set."));
}

#[test]
fn stays_quiet_on_flags_snake_case_and_hybrids() {
    assert!(!query_might_contain_paths("run it with --no-cache maybe"));
    assert!(!query_might_contain_paths(
        "where is background_image_table used"
    ));
    assert!(!query_might_contain_paths("the foo_bar-baz helper"));
}
