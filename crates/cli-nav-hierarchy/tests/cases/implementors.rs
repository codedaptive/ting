use super::*;

/// Fork lines 110-129.
#[test]
fn rit_lists_a_traits_implementors_and_marks_the_cfg_test_mock_as_test_code() {
    let out = json(&["Store"]);
    assert_eq!(out["ambiguous"], false);
    assert_eq!(out["definitions"].as_array().unwrap().len(), 1);
    let def = &out["definitions"][0];
    assert_eq!(def["definition"]["kind"], "trait");
    assert_eq!(def["directSubtypes"], 2);
    let mut rows: Vec<_> = rows_of(def)
        .iter()
        .map(|r| (
            r["name"].as_str().unwrap().to_string(),
            r["relation"].as_str().unwrap().to_string(),
            r["test"].as_bool().unwrap(),
            format!("{}:{}", r["filePath"].as_str().unwrap(), r["startLine"]),
        ))
        .collect();
    rows.sort();
    assert_eq!(rows, [
        ("MockStore".to_string(), "implements".to_string(), true, "store-real/src/lib.rs:8".to_string()),
        ("RealStore".to_string(), "implements".to_string(), false, "store-real/src/lib.rs:2".to_string()),
    ]);
    let names: Vec<_> = rows_of(def).iter().map(|r| r["name"].as_str().unwrap()).collect();
    for dependent in ["save", "build", "put"] {
        assert!(!names.contains(&dependent), "{names:?}");
    }
}

/// Fork lines 131-138.
#[test]
fn rit_prints_one_line_per_implementor_with_its_location_and_a_test_tag() {
    let (code, out, err) = run_fixture(&["Store"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("Implementations of trait Store (rust)"), "{out}");
    assert!(line_of(&out, &["struct", "RealStore", "implements", "store-real/src/lib.rs:2"]).is_some(), "{out}");
    assert!(line_of(&out, &["struct", "MockStore", "implements", "store-real/src/lib.rs:8", "[test]"]).is_some(), "{out}");
    assert!(!out.contains("save"), "{out}");
}

/// Fork lines 140-157.
#[test]
fn rit_lists_direct_implementors_by_default_and_follows_subclasses_with_depth() {
    let direct = json(&["Shape"]);
    let direct_rows = rows_of(&direct["definitions"][0]);
    let mut pairs: Vec<_> = direct_rows
        .iter()
        .map(|r| (r["name"].as_str().unwrap().to_string(), r["depth"].as_u64().unwrap()))
        .collect();
    pairs.sort();
    assert_eq!(pairs, [("MockShape".to_string(), 1), ("Square".to_string(), 1)]);
    assert_eq!(direct_rows.iter().find(|r| r["name"] == "MockShape").unwrap()["test"], true);

    let deep = json(&["Shape", "--depth", "2"]);
    let deep_rows: Vec<_> = rows_of(&deep["definitions"][0])
        .iter()
        .map(|r| (
            r["name"].as_str().unwrap().to_string(),
            r["depth"].as_u64().unwrap(),
            r["relation"].as_str().unwrap().to_string(),
            r.get("via").map(|via| via.as_str().unwrap().to_string()),
        ))
        .collect();
    let mut first = deep_rows[..2].to_vec();
    first.sort();
    assert_eq!(first, [
        ("MockShape".to_string(), 1, "implements".to_string(), None),
        ("Square".to_string(), 1, "implements".to_string(), None),
    ]);
    assert_eq!(deep_rows[2..], [("Cube".to_string(), 2, "extends".to_string(), Some("Square".to_string()))]);

    let (_, text, _) = run_fixture(&["Shape", "-d", "2"]);
    let cube = line_of(&text, &["class", "Cube", "extends", "Square", "ts/shapes.ts:3"]);
    assert!(cube.is_some_and(|line| line.starts_with("    class") && line.contains("extends Square")), "{text}");
}
