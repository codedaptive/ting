use shared_model::Language;
use source_data::IndexAnswer;
use shared_model::ScanConfig;
use source_model::*;
use std::path::Path;

#[test]
fn marker_precedence() {
    let overrides = [(".json".into(), Language::Rust)].into();
    let template = "templates/x.json";
    assert_eq!(
        project_language(template, None, Some(&overrides), |_| true),
        Language::Liquid
    );
    assert_eq!(
        project_language(template, None, Some(&overrides), |_| false),
        Language::Rust
    );
    assert!(project_source(template, None, |_| true));
    assert!(!project_source(template, None, |_| false));
    assert!(project_source("lib.rs", None, |_| panic!()));
    assert_eq!(
        project_language("lib.js", Some("// @flow"), None, |_| panic!()),
        Language::Tsx
    );
}

#[test]
fn ignore_precedence() {
    let defaults = defaults_only_ignore();
    let project = DefaultIgnore::from_patterns(&["lib/".into()]);
    let opt = optional_rules(&["outer/lib/".into(), "node_modules/".into()]);
    let skipped = |rel, rules| gitlink_embedded_repo_skipped(rel, "outer/", &defaults, &project, rules);
    assert!(skipped("node_modules/", opt.as_ref()));
    assert!(skipped("lib/", None));
    assert!(!skipped("lib/", opt.as_ref()));
    assert!(!skipped("src/", None));
    assert_eq!(
        unlisted_reason("outer/lib/x", opt.as_ref(), || panic!()),
        IndexAnswer::Excluded
    );
    assert_eq!(unlisted_reason("x", None, || false), IndexAnswer::NotSource);
    assert_eq!(unlisted_reason("x", None, || true), IndexAnswer::Ignored);
}

#[test]
fn scope_rules() {
    let scan = ScanConfig {
        include: vec!["lib/keep/".into(), "node_modules/".into()],
        exclude: vec!["lib/keep/skip".into()],
        ..Default::default()
    };
    let rules = |pattern: &str| DefaultIgnore::from_patterns(&[pattern.into()]);
    let scope = ScopeIgnore::new(
        &scan,
        rules("lib/"),
        vec![
            ("lib/sub/".into(), rules("nested/")),
            ("lib/sub/nested/".into(), rules("a")),
        ],
        ["[dir]/".into(), "[dir]/".into()],
    );
    assert_eq!(scope.ignored_directories().collect::<Vec<_>>(), ["[dir]/"]);
    for rel in ["lib/", "lib/sub/", "lib/sub/nested/b", "lib/keep/", "lib/keep/a", "d/a"] {
        assert!(!scope.ignores(rel), "{rel}");
    }
    for rel in [
        "lib/a",
        "lib/keep/skip",
        "lib/sub/nested/a",
        "node_modules/a",
        "[dir]/a",
    ] {
        assert!(scope.ignores(rel), "{rel}");
    }
}

#[test]
fn listing() {
    assert!(collapse_ignored_listing([], "db").is_empty());
    let entries = ["a/", "a/b", "a/b", "b/", "db/a", "x/.git/y", ".codegraph/y", "b2"];
    assert_eq!(
        collapse_ignored_listing(entries, "db"),
        ["a/b".into(), "b/".into(), "b2".into()].into()
    );
    for name in [".git", ".ccting", "db"] {
        assert!(skip_folder(name, "db"));
    }
    assert!(!skip_folder(".github", "db"));
}

#[test]
fn settings_edits() {
    for input in [None, Some(b"false".as_slice()), Some(br#"{"includeIgnored":0}"#)] {
        assert_eq!(
            merge_patterns(input, &[]).unwrap(),
            ("{\n  \"includeIgnored\": []\n}\n".into(), 0)
        );
    }
    assert_eq!(
        merge_patterns(Some(b"{"), &[]).unwrap_err().kind(),
        std::io::ErrorKind::InvalidData
    );
    let bytes = br#"{"x":"\ud800","includeIgnored":["a",0,"a"],"number":1e999}"#;
    let (text, n) = merge_patterns(Some(bytes), &["a".into(), " b ".into(), " b ".into()]).unwrap();
    assert_eq!(n, 1);
    assert!(text.contains(r#""x": "\ud800""#));
    assert!(text.contains(r#""number": null"#));
    assert!(text.contains("\" b \""));
    assert_eq!(
        decode_settings(text.as_bytes()).unwrap().0.scan.include_ignored,
        ["a", "a", "b"]
    );
}

#[test]
fn warning_context() {
    let file = Path::new("f");
    assert_eq!(config_warning(file, "bad", None), "[Ting] bad { file: 'f' }");
    assert_eq!(
        config_warning(file, "%% %j %s", Some("x")),
        r#"[Ting] % {"file":"f","error":"x"} %s"#
    );
    assert_eq!(config_warning(file, "%d", None), "[Ting] NaN");
    assert_eq!(config_warning(file, "%c", None), "[Ting] ");
    assert_eq!(config_warning(file, "%s", None), "[Ting] { file: 'f' }");
    assert!(config_warning(Path::new(&"x".repeat(10_001)), "bad", None).contains("1 more character"));
}

#[test]
fn array_depth() {
    use liquid::json::{js_value_string, parse_json};
    for (depth, expected) in [(256, "7"), (257, "")] {
        let text = format!("{}7{}", "[".repeat(depth), "]".repeat(depth));
        let parsed = parse_json(&text.encode_utf16().collect::<Vec<_>>(), false).unwrap();
        assert_eq!(js_value_string(&parsed, parsed.len() - 1), expected);
        let settings = format!(r#"{{"extensions":{{"x":{text}}}}}"#);
        assert!(decode_settings(settings.as_bytes()).unwrap().1[0].contains("\"7\""));
    }
}
