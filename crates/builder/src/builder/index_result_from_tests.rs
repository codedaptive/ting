// codechi:test zut
use super::WorkerBuilt;
use ::index::IndexResult;

pub(super) fn through_worker(result: &IndexResult) -> IndexResult {
    let line = serde_json::to_string(&WorkerBuilt::from(result)).unwrap();
    serde_json::from_str::<WorkerBuilt>(&line).unwrap().into()
}
