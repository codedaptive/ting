// codechi:test zit
use serde_json::{json, Map, Value};

use super::files_args::FilesArgs;
use super::files_format::FilesFormat;
use super::read_files_args::read_files_args;

fn read(args: Value) -> FilesArgs {
    let Value::Object(map) = args else {
        panic!("not an object")
    };
    read_files_args(&map)
}

#[test]
fn no_arguments_is_the_whole_tree_with_metadata() {
    let expected = FilesArgs {
        path: None,
        pattern: None,
        format: FilesFormat::Tree,
        include_metadata: true,
        max_depth: None,
    };
    assert_eq!(read_files_args(&Map::new()), expected);
}

#[test]
fn reads_each_argument_with_the_forks_coercions() {
    let args = read(
        json!({"path": "src", "pattern": "*.rs", "format": "flat", "includeMetadata": false, "maxDepth": 3}),
    );
    assert_eq!(args.path.as_deref(), Some("src"));
    assert_eq!(args.pattern.as_deref(), Some("*.rs"));
    assert_eq!(
        (args.format, args.include_metadata, args.max_depth),
        (FilesFormat::Flat, false, Some(3.0))
    );
    assert_eq!(
        read(json!({"format": "grouped"})).format,
        FilesFormat::Grouped
    );
    assert_eq!(read(json!({"format": "list"})).format, FilesFormat::Tree);
    assert_eq!(read(json!({"format": 5})).format, FilesFormat::Tree);
    assert!(read(json!({"includeMetadata": "false"})).include_metadata);
    assert!(read(json!({"includeMetadata": 0})).include_metadata);
    assert_eq!(read(json!({"path": "", "pattern": ""})).path, None);
    assert_eq!(read(json!({"path": null})).path, None);
}

#[test]
fn max_depth_is_read_as_a_number_and_clamped() {
    let depth = |v: Value| read(json!({ "maxDepth": v })).max_depth;
    assert_eq!(depth(json!(0)), Some(1.0));
    assert_eq!(depth(json!(99)), Some(20.0));
    assert_eq!(depth(json!(2.5)), Some(2.5));
    assert_eq!(depth(json!(" 4 ")), Some(4.0));
    assert_eq!(depth(json!("")), Some(1.0));
    assert_eq!(depth(json!(true)), Some(1.0));
    assert!(depth(json!("deep")).unwrap().is_nan());
    assert!(depth(json!({})).unwrap().is_nan());
    assert_eq!(depth(Value::Null), None);
}
