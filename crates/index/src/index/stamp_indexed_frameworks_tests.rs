// codechi:test zut
use super::stamp_indexed_frameworks;

fn writes_for(extracted: &[String], resolver: &[String]) -> Vec<(String, String)> {
    let mut writes = Vec::new();
    stamp_indexed_frameworks(extracted, resolver, &mut |key, value| writes.push((key.into(), value.into())));
    writes
}

#[test]
fn zut_sorted_sets_are_written_in_order_and_since_is_cleared() {
    // 4fdda779 src/index.ts:1043-1050
    let extracted = vec!["react".into(), "express".into()];
    let resolver = vec!["vue".into(), "angular".into()];
    assert_eq!(writes_for(&extracted, &resolver), [
        ("frameworks_at_index".into(), "[\"express\",\"react\"]".into()),
        ("frameworks_since_index".into(), "".into()),
        ("resolver_frameworks_at_index".into(), "[\"angular\",\"vue\"]".into()),
    ]);
}

#[test]
fn zut_empty_sets_are_written_as_json_arrays() {
    // 4fdda779 src/index.ts:1048-1050
    assert_eq!(writes_for(&[], &[]), [
        ("frameworks_at_index".into(), "[]".into()),
        ("frameworks_since_index".into(), "".into()),
        ("resolver_frameworks_at_index".into(), "[]".into()),
    ]);
}

#[test]
fn zut_framework_names_are_json_escaped() {
    // 4fdda779 src/index.ts:1048-1050
    assert_eq!(writes_for(&["a\"b".into()], &["x\\y".into()]), [
        ("frameworks_at_index".into(), "[\"a\\\"b\"]".into()),
        ("frameworks_since_index".into(), "".into()),
        ("resolver_frameworks_at_index".into(), "[\"x\\\\y\"]".into()),
    ]);
}
