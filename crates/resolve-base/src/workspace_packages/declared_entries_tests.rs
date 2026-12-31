// codechi:test zit
//! A package root reads `exports` then `main` fields; a subpath reads `exports` only.

use super::declared_entries::declared_entries;
use super::package_entries::PackageEntries;

fn entries() -> PackageEntries {
    PackageEntries {
        exports: Some(vec![
            (".".into(), vec!["p/a.ts".into()]),
            ("./w".into(), vec!["p/w.ts".into()]),
        ]),
        main: Some(vec!["p/a.ts".into(), "p/dist/a.js".into()]),
    }
}

#[test]
fn the_root_reads_exports_then_main_without_repeats() {
    assert_eq!(
        declared_entries(Some(&entries()), ""),
        ["p/a.ts", "p/dist/a.js"]
    );
}

#[test]
fn a_subpath_reads_exports_only() {
    assert_eq!(declared_entries(Some(&entries()), "/w"), ["p/w.ts"]);
    assert!(declared_entries(Some(&entries()), "/other").is_empty());
}

#[test]
fn no_manifest_entries_declare_nothing() {
    assert!(declared_entries(None, "").is_empty());
    let only_main = PackageEntries {
        exports: None,
        main: Some(vec!["p/m.js".into()]),
    };
    assert_eq!(declared_entries(Some(&only_main), ""), ["p/m.js"]);
}
