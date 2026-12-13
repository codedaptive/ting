use shared::{test_support::TempDir, Language};
use source_files_language::{detect_language, is_source_file};
use source_model::is_code_file;
use std::collections::HashMap;

fn path_only(path: &str) -> Language {
    detect_language(path, None, None, None)
}

fn with_source(path: &str, source: &str) -> Language {
    detect_language(path, Some(source), None, None)
}

#[test]
fn full_names_take_precedence_over_case_insensitive_extensions() {
    let cases = [
        ("src/index.ts", Language::Typescript),
        ("components/Button.tsx", Language::Tsx),
        ("index.js", Language::Javascript),
        ("App.jsx", Language::Jsx),
        ("config.mjs", Language::Javascript),
        ("main.py", Language::Python),
        ("main.go", Language::Go),
        ("lib.rs", Language::Rust),
        ("Main.java", Language::Java),
        ("main.c", Language::C),
        ("utils.h", Language::C),
        ("main.cpp", Language::Cpp),
        ("class.hpp", Language::Cpp),
        ("Program.cs", Language::Csharp),
        ("index.php", Language::Php),
        ("app.rb", Language::Ruby),
        ("ViewController.swift", Language::Swift),
        ("MainActivity.kt", Language::Kotlin),
        ("build.gradle.kts", Language::Kotlin),
        ("main.dart", Language::Dart),
        ("AppDelegate.m", Language::Objc),
        ("ViewController.mm", Language::Objc),
        ("Shaders.metal", Language::Cpp),
        ("kernels/scan.cu", Language::Cpp),
        ("include/reduce.cuh", Language::Cpp),
        ("src/my_server.erl", Language::Erlang),
        ("include/records.hrl", Language::Erlang),
        ("bin/release_tool.escript", Language::Erlang),
        ("contracts/Vault.sol", Language::Solidity),
        ("main.tf", Language::Terraform),
        ("terraform.tfvars", Language::Terraform),
        ("versions.tofu", Language::Terraform),
        ("entry/src/main/ets/pages/Index.ets", Language::Arkts),
        ("entry/src/main/ets/common/utils.ts", Language::Typescript),
        ("pkgs/development/tools/misc/codegraph/default.nix", Language::Nix),
        ("Main.scala", Language::Scala),
        ("script.sc", Language::Scala),
        ("SRC/MAIN.PY", Language::Python),
        ("src/myapp.app.src", Language::Erlang),
        ("ebin/myapp.app", Language::Erlang),
        ("legacy/module.src", Language::Unknown),
        ("conf/routes", Language::Yaml),
        ("app/conf/admin.routes", Language::Yaml),
    ];
    for (path, language) in cases {
        assert_eq!(path_only(path), language, "{path}");
    }
}

#[test]
fn file_contents_disambiguate_headers_flow_and_include_files() {
    assert_eq!(path_only("defs.inc"), Language::Php);
    for (path, text, expected) in [
        ("Foo.h", "@interface Foo : NSObject\n@end\n", Language::Objc),
        ("stdio.h", "#ifndef STDIO_H\nvoid printf();\n#endif\n", Language::C),
        ("min.h", "struct Base {};\nstruct Derived : Base {};\n", Language::Cpp),
        ("ns.h", "namespace a { int x; }\n", Language::Cpp),
        ("a.c", "namespace a {}\n", Language::C),
        ("js/S.js", "/**\n * @flow strict-local\n */\nclass S {}\n", Language::Tsx),
        ("js/S.jsx", "// @flow\nconst a = 1;\n", Language::Tsx),
        ("js/plain.js", "function plain() {}", Language::Javascript),
        ("js/x.js", "// @noflow\nconst a = 1;", Language::Javascript),
        ("src/defs.inc", "{$IFDEF VER150}\n  {$DEFINE DELPHI7}\n{$ENDIF}\n", Language::Pascal),
        ("page.inc", "<?php\nfunction mymodule_help() {}\n", Language::Php),
        ("tbl.inc", "#define X 1\n", Language::Php),
        ("defs.inc", "", Language::Php),
    ] {
        assert_eq!(with_source(path, text), expected, "{path}: {text}");
    }
}

#[test]
fn lets_an_override_win_and_never_second_guesses_an_inc_mapping() {
    let php: HashMap<String, Language> = [(".inc".to_string(), Language::Php)].into();
    assert_eq!(detect_language("defs.inc", Some("{$DEFINE X}\n"), Some(&php), None), Language::Php);
    let cpp: HashMap<String, Language> = [(".inc".to_string(), Language::Cpp)].into();
    assert_eq!(detect_language("defs.inc", Some("#define X 1\n"), Some(&cpp), None), Language::Cpp);
    let pascal: HashMap<String, Language> = [(".inc".to_string(), Language::Pascal)].into();
    assert_eq!(detect_language("page.inc", Some("<?php echo 1;"), Some(&pascal), None), Language::Pascal);
    let custom: HashMap<String, Language> = [(".jsm".to_string(), Language::Javascript)].into();
    assert_eq!(detect_language("lib/a.JSM", None, Some(&custom), None), Language::Javascript);
}

#[test]
fn reads_a_theme_json_template_as_liquid_only_inside_a_theme() {
    let temp = TempDir::new("detect-shopify");
    let root = temp.path.as_path();
    std::fs::create_dir_all(root.join("layout")).unwrap();
    std::fs::write(root.join("layout/theme.liquid"), "").unwrap();
    assert_eq!(detect_language("templates/product.json", None, None, Some(root)), Language::Liquid);
    assert_eq!(detect_language("templates/product.json", None, None, None), Language::Unknown);
}

#[test]
fn classifies_code_files() {
    for (path, expected) in [
        ("src/a.rs", true),
        ("b.ts", true),
        ("c.yaml", true),
        ("d.yml", true),
        ("e.xml", true),
        ("f.properties", true),
        ("conf/routes", true),
        ("x.zig", true),
        ("y.pl", true),
        ("Z.PL", true),
        ("Cargo.toml", false),
        ("package.json", false),
        ("Cargo.lock", false),
        ("README.md", false),
        ("Makefile", false),
        (".env", false),
        (".bashrc", false),
        ("notes.txt", false),
        ("a.v1/Makefile", false),
    ] {
        assert_eq!(is_code_file(path), expected, "{path}");
    }
}

#[test]
fn discovery_checks_markers_and_overrides() {
    let temp = TempDir::new("source-marker");
    let root = Some(temp.path.as_path());
    assert!(!is_source_file("templates/a.json", None, root));
    std::fs::create_dir(temp.join("layout")).unwrap();
    std::fs::write(temp.join("layout/theme.liquid"), "").unwrap();
    assert!(is_source_file("templates/a.json", None, root));
    assert!(is_source_file("x.rs", None, None));
    assert!(is_source_file("x.extra", Some(&[(".extra".into(), Language::Go)].into()), None));
    assert!(!is_source_file("x.extra", None, None));
}
