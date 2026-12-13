use shared_model::Language;
use source_model::*;

#[test]
fn names_and_overrides() {
    for (ext, expected) in EXTENSION_MAP {
        let name = format!("FILE{}", ext.to_uppercase());
        assert!(is_source_file(&name, None));
        assert_eq!(detect_language(&name, None, None), expected);
    }
    for path in ["conf/routes", "dir/conf/routes", "x.routes"] {
        assert!(is_play_routes_file(path));
        assert!(is_source_file(path, None));
        assert_eq!(detect_language(path, None, None), Language::Yaml);
    }
    for path in ["a.APP", "a.app.SRC"] {
        assert!(is_erlang_app_file(path));
        assert!(is_source_file(path, None));
        assert_eq!(detect_language(path, None, None), Language::Erlang);
    }
    for path in ["", "routes", "a.src", "dir.v2/Makefile", "a.strange"] {
        assert!(!is_play_routes_file(path) && !is_erlang_app_file(path));
        assert!(!is_source_file(path, None));
        assert_eq!(detect_language(path, None, None), Language::Unknown);
    }
    let map = [(".inc".into(), Language::Php), (".extra".into(), Language::Go)].into();
    assert!(is_source_file("x.EXTRA", Some(&map)));
    assert_eq!(detect_language("x.EXTRA", None, Some(&map)), Language::Go);
    assert_eq!(detect_language("a.inc", Some("{$DEFINE X}"), Some(&map)), Language::Php);
    assert_eq!(detect_language("a.inc", Some("{$DEFINE X}"), None), Language::Pascal);
    assert_eq!(detect_language("a.h", Some("namespace n {}"), None), Language::Cpp);
    assert_eq!(detect_language("a.h", Some("@interface Foo"), None), Language::Objc);
    assert_eq!(detect_language("a.h", Some(""), None), Language::C);
    assert_eq!(detect_language("a.jsx", Some("// @flow"), None), Language::Tsx);
    assert!(is_code_file("x.rs") && is_code_file("x.ZIG"));
    assert!(!is_code_file(".env") && !is_code_file("a.txt"));
}

#[test]
fn pragmas() {
    assert!(has_flow_pragma("#!js\n/* @flow */"));
    for s in ["x // @flow", "// @flowing", "/* @flow @noflow */", ""] {
        assert!(!has_flow_pragma(s));
    }
    assert!(has_flow_pragma(&format!("{}// @flow", " ".repeat(4088))));
    assert!(!has_flow_pragma(&format!("{}// @flow", " ".repeat(4089))));
}

#[test]
fn theme_markers() {
    let exists = |p: &str| matches!(p, "config/settings_schema.json" | "templates/t/layout/theme.liquid");
    assert_eq!(
        shopify_theme_root("templates/t/sections/x.json", exists, None).as_deref(),
        Some("templates/t")
    );
    assert_eq!(shopify_theme_root("assets/x", exists, None).as_deref(), Some(""));
    assert_eq!(shopify_theme_root("assets/x", exists, Some(&["sections"])), None);
    assert!(is_shopify_liquid_json("TeMPlates/a.JSON", exists));
    assert!(is_shopify_liquid_json("sections/b.json", exists));
    assert!(!is_shopify_liquid_json("sections/b.json", |_| false));
    for p in [
        "sections/.json",
        "sections/a\nb.json",
        "assets/x.json",
        "templates/a.js",
    ] {
        assert!(!is_shopify_liquid_json(p, |_| panic!()));
    }
}

#[test]
fn packets() {
    assert!(has_mpeg_ts_extension("a.TS"));
    assert!(!has_mpeg_ts_extension(".ts") && !has_mpeg_ts_extension("x.tsx"));
    let mut head = vec![b' '; MPEG_TS_SNIFF_BYTES];
    for i in (0..head.len()).step_by(188) {
        head[i] = b'G';
    }
    head[1..47].fill(0);
    assert!(!is_mpeg_transport_stream(&head));
    head[47] = 0;
    assert!(is_mpeg_transport_stream(&head));
    assert!(!is_mpeg_transport_stream(&head[..188 * 15]));
    head[188] = 0;
    assert!(!is_mpeg_transport_stream(&head));
}
