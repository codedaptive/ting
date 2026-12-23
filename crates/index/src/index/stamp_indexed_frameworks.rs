use crate::{FRAMEWORKS_AT_INDEX_KEY, FRAMEWORKS_SINCE_INDEX_KEY, RESOLVER_FRAMEWORKS_AT_INDEX_KEY, RESOLVER_FRAMEWORKS_NOW_KEY};

pub(crate) fn stamp_indexed_frameworks(extracted: &[String], resolver: &[String], write: &mut dyn FnMut(&str, &str)) {
    write(FRAMEWORKS_AT_INDEX_KEY, &sorted_json(extracted));
    write(FRAMEWORKS_SINCE_INDEX_KEY, "");
    let resolver = sorted_json(resolver);
    write(RESOLVER_FRAMEWORKS_AT_INDEX_KEY, &resolver);
    write(RESOLVER_FRAMEWORKS_NOW_KEY, &resolver);
}

fn sorted_json(names: &[String]) -> String {
    let mut sorted = names.to_vec();
    sorted.sort();
    serde_json::Value::from(sorted).to_string()
}
