// codechi:test zut
use std::collections::HashMap;

use super::detect_language;
use ::shared::Language;

fn path_only(path: &str) -> Language {
    detect_language(path, None, None, None)
}

fn with_source(path: &str, source: &str) -> Language {
    detect_language(path, Some(source), None, None)
}

#[test]
fn detects_by_extension() {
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
    ];
    for (path, language) in cases {
        assert_eq!(path_only(path), language, "{path}");
    }
}

#[test]
fn routes_by_full_name_before_the_extension() {
    assert_eq!(path_only("src/myapp.app.src"), Language::Erlang);
    assert_eq!(path_only("ebin/myapp.app"), Language::Erlang);
    assert_eq!(path_only("legacy/module.src"), Language::Unknown);
    assert_eq!(path_only("conf/routes"), Language::Yaml);
    assert_eq!(path_only("app/conf/admin.routes"), Language::Yaml);
}

#[test]
fn returns_unknown_for_unsupported_or_missing_extensions() {
    assert_eq!(path_only("styles.css"), Language::Unknown);
    assert_eq!(path_only("data.json"), Language::Unknown);
    assert_eq!(path_only("Makefile"), Language::Unknown);
}

#[test]
fn reads_a_header_as_cpp_or_objc_from_its_source() {
    assert_eq!(with_source("Foo.h", "@interface Foo : NSObject\n@end\n"), Language::Objc);
    assert_eq!(with_source("stdio.h", "#ifndef STDIO_H\nvoid printf();\n#endif\n"), Language::C);
    assert_eq!(with_source("min.h", "struct Base {};\nstruct Derived : Base {};\n"), Language::Cpp);
    assert_eq!(with_source("ns.h", "namespace a { int x; }\n"), Language::Cpp);
    // Only `.h` is reconsidered: a `.c` file stays C whatever it holds.
    assert_eq!(with_source("a.c", "namespace a {}\n"), Language::C);
}

#[test]
fn reads_a_flow_typed_js_file_as_tsx() {
    assert_eq!(with_source("js/S.js", "/**\n * @flow strict-local\n */\nclass S {}\n"), Language::Tsx);
    assert_eq!(with_source("js/S.jsx", "// @flow\nconst a = 1;\n"), Language::Tsx);
    assert_eq!(with_source("js/plain.js", "function plain() {}"), Language::Javascript);
    assert_eq!(with_source("js/x.js", "// @noflow\nconst a = 1;"), Language::Javascript);
}

#[test]
fn reads_an_inc_file_by_content() {
    assert_eq!(with_source("src/defs.inc", "{$IFDEF VER150}\n  {$DEFINE DELPHI7}\n{$ENDIF}\n"), Language::Pascal);
    assert_eq!(with_source("page.inc", "<?php\nfunction mymodule_help() {}\n"), Language::Php);
    assert_eq!(with_source("tbl.inc", "#define X 1\n"), Language::Php);
    assert_eq!(path_only("defs.inc"), Language::Php);
    assert_eq!(with_source("defs.inc", ""), Language::Php);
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

/// Fork __tests__/extraction.test.ts:12063-12067: COBOL sources and copybooks, in either case.
#[test]
fn zut_detects_cobol_sources_and_copybooks() {
    for path in ["app/cbl/CBACT01C.cbl", "app/cbl/CBSTM03A.CBL", "prog.cob", "app/cpy/CVACT01Y.cpy"] {
        assert_eq!(path_only(path), Language::Cobol, "{path}");
    }
}

/// Fork __tests__/extraction.test.ts:12277-12279.
#[test]
fn zut_detects_vb_as_vbnet() {
    for path in ["Service.vb", "app/Forms/MainForm.vb"] {
        assert_eq!(path_only(path), Language::Vbnet, "{path}");
    }
}

#[cfg(test)]
mod integration {
    use super::*;

    #[test]
    fn reads_a_theme_json_template_as_liquid_only_inside_a_theme() {
        let root = std::env::temp_dir().join(format!("tessera-detect-shopify-{}", std::process::id()));
        std::fs::create_dir_all(root.join("layout")).unwrap();
        std::fs::write(root.join("layout/theme.liquid"), "").unwrap();
        assert_eq!(detect_language("templates/product.json", None, None, Some(&root)), Language::Liquid);
        assert_eq!(detect_language("templates/product.json", None, None, None), Language::Unknown);
        std::fs::remove_dir_all(&root).unwrap();
    }
}
