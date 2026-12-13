use shared_model::Language;
use source_data::ParsedConfig;
use source_model::liquid::json::{js_truthy, js_value_string, parse_json};
use source_model::*;

#[test]
fn settings_and_warnings() {
    assert!(decode_settings(b"{bad").is_none());
    assert!(decode_settings(br#"{"include":[],}"#).is_none());
    for value in [b"42".as_slice(), b"[]", b"{}"] {
        assert_eq!(decode_settings(value).unwrap(), (ParsedConfig::default(), vec![]));
    }
    let (settings, warnings) = decode_settings(
        br#"{
        "include":[" a ", "", false, "b"], "exclude":1, "includeIgnored":[" repo/ "],
        "deprioritize":["low"], "extensions":{" FOO ":"lua",".foo":"rust","bad":"nope","a.b":"go"}
    }"#,
    )
    .unwrap();
    assert_eq!(warnings.len(), 5);
    assert_eq!(settings.deprioritize, ["low"]);
    let config = settings.scan;
    assert_eq!(config.include, ["a", "b"]);
    assert!(config.exclude.is_empty());
    assert_eq!(config.include_ignored, ["repo/"]);
    assert_eq!(config.overrides, [(".foo".into(), Language::Rust)].into());
    assert_eq!(config.index_folder, ".ccting");
    assert_eq!(
        decode_settings(b"{\"include\":[\"\xff\"]}").unwrap().0.scan.include,
        ["�"]
    );
}

#[test]
fn properties_and_values() {
    let units = |s: &str| s.encode_utf16().collect::<Vec<_>>();
    let props = [(units("z"), 0), (units("2"), 1), (units("1"), 2), (units("z"), 3)];
    let ordered: Vec<_> = ordered_properties(&props).iter().map(|(_, i)| *i).collect();
    assert_eq!(ordered, [2, 1, 3]);
    let values = parse_json(&units(r#"{"a":false,"a":true}"#), false).unwrap();
    let obj = &values.last().unwrap().kind;
    assert_eq!(config_property(obj, "a"), Some(1));
    assert_eq!(config_property(obj, "b"), None);
    assert_eq!(config_property(&values[0].kind, "a"), None);
    let values = parse_json(&units(r#"[null,0,false,"",1,true,"x",{},[]]"#), false).unwrap();
    assert!(values[..4].iter().all(|v| !js_truthy(v)));
    assert!(values[4..].iter().all(js_truthy));
    assert_eq!(js_value_string(&values, 0), "null");
    assert_eq!(
        js_value_string(&values, values.len() - 1),
        ",0,false,,1,true,x,[object Object],"
    );
    assert!(parse_json(&units("[1,]"), false).is_none());
    assert!(parse_json(&units("/*comment*/[1,]"), true).is_some());
    assert!(parse_json(&[], true).is_none());
}

#[test]
fn language_helpers() {
    use cpp::{literal_end, RawStrings};
    assert!(pascal::is_pascal_system_name("writeln"));
    assert!(!pascal::is_pascal_system_name("WriteLn"));
    assert!(!pascal::is_pascal_system_name("unknown_function"));
    assert_eq!(literal_end(b"u8'x'", 0), Some(5));
    assert_eq!(literal_end(b"1'000", 1), None);
    let input: Vec<_> = "R\"(abc)\"!".encode_utf16().collect();
    let raw = RawStrings::mask(&input);
    assert_eq!(raw.masked[..8], [0; 8]);
    assert_eq!(raw.restore(vec![]), input);
    let mut edited = raw.masked.clone();
    edited[1] = 32;
    let mut expected = input;
    expected[1] = 32;
    assert_eq!(raw.restore(edited), expected);
    assert_eq!(RawStrings::mask(&[]).restore(vec![1]), [1]);
}
