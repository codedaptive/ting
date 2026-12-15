use shared_files::*;

#[test]
fn test_names_and_support_trees_count_for_both_ranking_and_resolution() {
    for path in [
        "test_main.py",
        "pkg/test_main.py///",
        "src/page.spec.ts",
        "lib/a_test.go",
        "src/UserTest.kt",
        "app/iosTests/X.swift",
        "my-testing/src/a.rs",
        "src/__mocks__/net.js",
        "foo_unittest/a.cc",
        "a_unittest.cc",
        "unittests/a.cc",
        "test-utils/src/a.rs",
        "src/testdata/a.json",
        "app/fakes/net.go",
    ] {
        assert!(is_test_path(path) && is_test_file(path), "{path}");
    }
    for path in [
        "src/latest.kt",
        "unittest/a.cc",
        "unittest.cc",
        "app/src/com/samples/a.kt",
        "src/demo/run.rs",
    ] {
        assert!(!is_test_path(path) && !is_test_file(path), "{path}");
    }
}

#[test]
fn ranking_also_deprioritizes_examples_and_fixtures_above_src() {
    for path in ["examples/run.rs", "pkg/fixtures/src/main.go", "app/benchmarks/load.js"] {
        assert!(!is_test_path(path) && is_test_file(path), "{path}");
    }
}

#[test]
fn generated_names_include_language_specific_suffixes_and_root_level_go_mocks() {
    for path in [
        "mock_db.go",
        "x/db_mock.go",
        "x/api_grpc.pb.go",
        "lib/a.pulsar.go",
        "x/a.generated.tsx",
        "lib/quux.g.dart",
        "x.gen.js",
        "x_pb2_grpc.py",
        "a.pb.cc",
        "a.g.cs",
        "FooGrpc.java",
        "vendor/app-min.js",
        "api.pb.swift",
        "src/api.generated.rs",
    ] {
        assert!(is_generated_file(path), "{path}");
    }
    for path in ["x/mock_db.go", "src/a.rs", "app/index.ts", "x.pb.go.bak"] {
        assert!(!is_generated_file(path), "{path}");
    }
}

#[test]
fn minification_requires_a_large_script_and_detects_code_density_or_a_loader() {
    let code = "f(x);".repeat(800);
    assert!(is_minified_content("bundle.CJS", &code));
    assert!(!is_minified_content("bundle.js", &code[1..]));
    assert!(!is_minified_content("bundle.ts", &code));
    assert!(!is_minified_content(
        "logo.js",
        &format!("const a='{}';", "x".repeat(5000))
    ));
    let readable = "let a = 1;\n".repeat(400);
    assert!(!is_minified_content("app.js", &readable));
    let webpack = format!("function __webpack_require__(id) {{}}\n{readable}");
    assert!(is_minified_content("app.mjs", &webpack));
}

#[test]
fn declaration_suffixes_are_case_insensitive_and_must_end_the_path() {
    let rows = [
        ("types/index.d.ts", true),
        ("a.d.mts", true),
        ("a.d.cts", true),
        ("A.D.TS", true),
        ("a.ts", false),
        ("a.d.tsx", false),
        ("a.d.ts.map", false),
        ("a.d.js", false),
        ("d.ts", false),
    ];
    for (path, expected) in rows {
        assert_eq!(is_declaration_file(path), expected, "{path}");
    }
}

#[test]
fn reads_the_clause_past_comments_and_build_constraints() {
    assert_eq!(
        go_package_clause("// Copyright\n\n//go:build !nomsgpack\n\npackage binding\n\nimport \"x\"\n").as_deref(),
        Some("binding")
    );
    assert_eq!(
        go_package_clause("/* license\n package notthis */\npackage gin // the root\n").as_deref(),
        Some("gin")
    );
    assert_eq!(go_package_clause("\u{FEFF}package main\n").as_deref(), Some("main"));
    assert_eq!(go_package_clause("// no clause\nfunc x() {}\n"), None);
}

#[test]
fn last_segment() {
    for (path, name) in [("", ""), ("/", ""), ("///", ""), ("a", "a"), ("a/b///", "b"), ("a\\b", "a\\b")] {
        assert_eq!(posix_basename(path), name);
    }
}
