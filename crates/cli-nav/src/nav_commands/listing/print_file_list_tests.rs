// codechi:test rit
//! The fork's `files --format flat|grouped` (`codegraph.ts:2035-2063` at `4fdda779`): paths in `localeCompare` order; groups by
//! language, larger first, ties in first-seen order (a stable sort).

use super::print_file_list;
use ::cli_support::UNICODE_GLYPHS;
use ::shared::{FileRecord, Language};
use ::tool_support::project::test_project::file_record;

/// Three TypeScript files, then two Python and two Go files (Python seen first).
fn records() -> Vec<FileRecord> {
    vec![
        file_record("src/b.ts", Language::Typescript, 3),
        file_record("lib/x.py", Language::Python, 1),
        file_record("Banana.ts", Language::Typescript, 2),
        file_record("go/main.go", Language::Go, 5),
        file_record("apple.ts", Language::Typescript, 0),
        file_record("go/util.go", Language::Go, 6),
        file_record("lib/a.py", Language::Python, 4),
    ]
}

fn print(grouped: bool, metadata: bool) -> String {
    let records = records();
    let files: Vec<&FileRecord> = records.iter().collect();
    let mut out = Vec::new();
    print_file_list(&files, grouped, metadata, &UNICODE_GLYPHS, &mut out).unwrap();
    String::from_utf8(out).unwrap()
}

#[test]
fn flat_lists_every_path_in_locale_order_with_language_and_count() {
    assert_eq!(
        print(false, true),
        "\nFiles (7):\n\n  apple.ts (typescript, 0 symbols)\n  Banana.ts (typescript, 2 symbols)\n  go/main.go (go, 5 symbols)\n  \
         go/util.go (go, 6 symbols)\n  lib/a.py (python, 4 symbols)\n  lib/x.py (python, 1 symbols)\n  src/b.ts (typescript, 3 symbols)\n"
    );
    assert_eq!(
        print(false, false),
        "\nFiles (7):\n\n  apple.ts\n  Banana.ts\n  go/main.go\n  go/util.go\n  lib/a.py\n  lib/x.py\n  src/b.ts\n"
    );
}

#[test]
fn grouped_puts_larger_languages_first_and_keeps_first_seen_order_for_ties() {
    assert_eq!(
        print(true, true),
        "\nFiles by Language (7 total):\n\n\
         typescript (3):\n  apple.ts (0 symbols)\n  Banana.ts (2 symbols)\n  src/b.ts (3 symbols)\n\n\
         python (2):\n  lib/a.py (4 symbols)\n  lib/x.py (1 symbols)\n\n\
         go (2):\n  go/main.go (5 symbols)\n  go/util.go (6 symbols)\n\n"
    );
    assert_eq!(
        print(true, false),
        "\nFiles by Language (7 total):\n\ntypescript (3):\n  apple.ts\n  Banana.ts\n  src/b.ts\n\n\
         python (2):\n  lib/a.py\n  lib/x.py\n\ngo (2):\n  go/main.go\n  go/util.go\n\n"
    );
}
