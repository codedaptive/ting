use super::status_facts::StatusFacts;
use super::status_part::StatusPart::{Counts, IndexSync, LayerBuild, Lineage};
use ::server_core::deadline::Deadline;
use ::server_core::projects::StatusLineageRead::{NotRead, Read};
use std::sync::mpsc::channel;

#[test]
fn collect_lineage() {
    let (tx, ready) = channel();
    tx.send(Read(vec![])).unwrap();
    let (tx, unanswered) = channel();
    drop(tx);
    for (receiver, expected, late) in [
        (None, Some(NotRead), vec![Counts, LayerBuild, IndexSync]),
        (Some(ready), Some(Read(vec![])), vec![Counts, LayerBuild, IndexSync]),
        (Some(unanswered), None, vec![Counts, Lineage, LayerBuild, IndexSync]),
    ] {
        let mut facts = StatusFacts { not_read_in_time: vec![Counts], ..Default::default() };
        facts.collect_lineage(&Deadline::unbounded(), receiver, &["indexSync", "layerBuild"]);
        assert_eq!(facts.lineage, expected, "{late:?}");
        assert_eq!(facts.not_read_in_time, late, "{expected:?}");
    }
}
