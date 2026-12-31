// codechi:test zut
//! `go_package_clause`: symbol-lookup-go-packages.test.ts `goPackageClause`.

use crate::go_package_clause;

#[test]
fn reads_the_clause_past_comments_and_build_constraints() {
    assert_eq!(
        go_package_clause(
            "// Copyright\n\n//go:build !nomsgpack\n\npackage binding\n\nimport \"x\"\n"
        )
        .as_deref(),
        Some("binding")
    );
    assert_eq!(
        go_package_clause("/* license\n package notthis */\npackage gin // the root\n").as_deref(),
        Some("gin")
    );
    assert_eq!(
        go_package_clause("\u{FEFF}package main\n").as_deref(),
        Some("main")
    );
    assert_eq!(go_package_clause("// no clause\nfunc x() {}\n"), None);
}
