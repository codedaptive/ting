//! `.inc` files through a cold build and a sync: the fork's "index and sync" cases of
//! `__tests__/pascal-inc-detection.test.ts` (4fdda779, from line 134), with its fixtures and expected values. `.inc`
//! is PHP's include extension and Pascal's; the language is read from the content, and a `ccting.json` mapping for
//! `.inc` wins, in the cold build and again in the sync.

use std::path::Path;

use ::index_build::index_repo;
use ::index_engine::sync_repo;
use ::index_types::IndexOptions;
use ::index_search::NoSearchSink;
use ::source_files_config::load_scan_config;
use ::source_files_validation::PROJECT_CONFIG_FILENAME;
use ::store_handle::Store;

use crate::support::{temp_tree, write};

/// The fork's `DIRECTIVES`: a Delphi compiler-switch include, directives only.
const DIRECTIVES: &str = "{ Compiler version switches }\n{$IFDEF VER150}\n  {$DEFINE DELPHI7}\n{$ENDIF}\n\
{$IFNDEF FPC}\n  {$WARN SYMBOL_PLATFORM OFF}\n{$ELSE}\n  {$MODE DELPHI}{$H+}\n{$ENDIF}\n";

/// The fork's `ROUTINES`: a procedure and a function, pulled into a unit with `{$I routines.inc}`.
const ROUTINES: &str = "procedure Foo;\nbegin\n  WriteLn('foo');\nend;\n\n\
function Bar(A: Integer): Integer;\nbegin\n  Result := A + 1;\nend;\n";

/// One thread, and the project's `ccting.json` read as the product's callers read it (`index_repo` itself reads
/// none: `IndexOptions::scan` is the caller's).
fn options(root: &Path) -> IndexOptions<'static> {
    IndexOptions { indexed_at: Some(1_000), threads: 1, scan: Some(load_scan_config(root)), ..IndexOptions::default() }
}

fn cold_build(root: &Path, db: &Path) -> Store {
    let store = Store::open_writer(db).unwrap();
    let result = index_repo(root, &store, &options(root), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    store
}

fn sync(root: &Path, store: &Store) {
    let result = sync_repo(root, store, &options(root), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
}

/// The language of the file record at `rel`.
fn language_of(store: &Store, rel: &str) -> Option<&'static str> {
    store.all_files().unwrap().into_iter().find(|f| f.path == rel).map(|f| f.language.as_str())
}

/// Whether the file record at `rel` carries no extraction errors.
fn no_errors(store: &Store, rel: &str) -> bool {
    let file = store.all_files().unwrap().into_iter().find(|f| f.path == rel).expect("indexed");
    file.errors.as_ref().is_none_or(|errors| errors.is_empty())
}

/// `kind:name:language` of each node in `rel` but its file node, sorted.
fn symbols_in(store: &Store, rel: &str) -> Vec<String> {
    let mut symbols: Vec<String> = store
        .nodes_by_file(rel)
        .unwrap()
        .into_iter()
        .filter(|n| n.kind.as_str() != "file")
        .map(|n| format!("{}:{}:{}", n.kind.as_str(), n.name, n.language.as_str()))
        .collect();
    symbols.sort();
    symbols
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    cases.check("rit_a_tree_of_pascal_includes_with_no_pas_file_is_indexed_as_pascal", move || {
        let tree = temp_tree("pascal-inc-only");
        let root = tree.root.join("repo");
        write(&root, "inc/defs.inc", DIRECTIVES);
        write(&root, "inc/routines.inc", ROUTINES);
        let store = cold_build(&root, &tree.root.join("index.db"));
        assert_eq!(language_of(&store, "inc/defs.inc"), Some("pascal"));
        assert_eq!(language_of(&store, "inc/routines.inc"), Some("pascal"));
        assert_eq!(symbols_in(&store, "inc/routines.inc"), ["function:Bar:pascal", "function:Foo:pascal"]);
        assert!(no_errors(&store, "inc/routines.inc"));
    });

    cases.check("rit_each_include_is_classified_by_content_and_a_sync_keeps_the_language", move || {
        let tree = temp_tree("pascal-inc-sync");
        let root = tree.root.join("repo");
        write(
            &root,
            "U.pas",
            "unit U;\n\ninterface\n\n{$I defs.inc}\n\nprocedure Foo;\n\nimplementation\n\n{$I routines.inc}\n\nend.\n",
        );
        write(&root, "defs.inc", DIRECTIVES);
        write(&root, "routines.inc", ROUTINES);
        write(&root, "drupal/mymodule.inc", "<?php\n\nfunction mymodule_helper() {\n  return 1;\n}\n");
        write(&root, "native/table.inc", "#define X 1\n#define Y 2\n");
        let store = cold_build(&root, &tree.root.join("index.db"));
        assert_eq!(language_of(&store, "defs.inc"), Some("pascal"));
        assert_eq!(language_of(&store, "routines.inc"), Some("pascal"));
        assert_eq!(language_of(&store, "drupal/mymodule.inc"), Some("php"));
        assert_eq!(language_of(&store, "native/table.inc"), Some("php"));
        // A directive-only fragment: a file record, no symbols, no errors.
        assert_eq!(symbols_in(&store, "defs.inc"), Vec::<String>::new());
        assert!(no_errors(&store, "defs.inc"));
        assert_eq!(symbols_in(&store, "routines.inc"), ["function:Bar:pascal", "function:Foo:pascal"]);
        assert_eq!(symbols_in(&store, "drupal/mymodule.inc"), ["function:mymodule_helper:php"]);

        write(&root, "defs.inc", &format!("{DIRECTIVES}{{$DEFINE USE_FAST_MM}}\n"));
        write(&root, "routines.inc", &format!("{ROUTINES}procedure Baz;\nbegin\nend;\n"));
        sync(&root, &store);
        assert_eq!(language_of(&store, "defs.inc"), Some("pascal"));
        assert_eq!(language_of(&store, "routines.inc"), Some("pascal"));
        assert_eq!(
            symbols_in(&store, "routines.inc"),
            ["function:Bar:pascal", "function:Baz:pascal", "function:Foo:pascal"]
        );
        assert_eq!(language_of(&store, "drupal/mymodule.inc"), Some("php"));
    });

    cases.check("rit_a_ccting_json_inc_mapping_wins_through_index_and_sync", move || {
        let tree = temp_tree("pascal-inc-mapping");
        let root = tree.root.join("repo");
        write(&root, PROJECT_CONFIG_FILENAME, r#"{"extensions":{".inc":"php"}}"#);
        write(&root, "defs.inc", DIRECTIVES);
        let store = cold_build(&root, &tree.root.join("index.db"));
        assert_eq!(language_of(&store, "defs.inc"), Some("php"));
        write(&root, "defs.inc", &format!("{DIRECTIVES}{{$DEFINE MORE}}\n"));
        sync(&root, &store);
        assert_eq!(language_of(&store, "defs.inc"), Some("php"));
    });
}
