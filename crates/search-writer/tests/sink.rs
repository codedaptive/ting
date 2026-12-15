use std::path::Path;

use shared_model::Node;
use search_rows::node;
use search_writer::SearchSink;

/// A sink that overrides none of the trait's defaults and records the node ids of each `rebuild` call.
#[derive(Default)]
struct RebuildRecorder {
    rebuilds: Vec<Vec<String>>,
}

impl SearchSink for RebuildRecorder {
    fn rebuild(&mut self, nodes: &[Node]) -> Result<(), String> {
        self.rebuilds
            .push(nodes.iter().map(|node| node.id.clone()).collect());
        Ok(())
    }
    fn begin(&mut self) -> Result<(), String> {
        Ok(())
    }
    fn replace_file(&mut self, _path: &str, _nodes: &[Node]) -> Result<(), String> {
        Ok(())
    }
    fn remove_file(&mut self, _path: &str) -> Result<(), String> {
        Ok(())
    }
    fn commit(&mut self) -> Result<(), String> {
        Ok(())
    }
    fn discard(&mut self, _db_path: &Path) -> Result<(), String> {
        Ok(())
    }
}

#[test]
fn rebuild_with_progress_defaults_to_one_rebuild_and_never_calls_progress() {
    let mut sink = RebuildRecorder::default();
    let mut pulses = 0;

    (&mut sink as &mut dyn SearchSink)
        .rebuild_with_progress(&[node("n1", "f", "a.ts"), node("n2", "f", "a.ts")], &mut || pulses += 1)
        .unwrap();

    assert_eq!(
        sink.rebuilds,
        vec![vec!["n1".to_string(), "n2".to_string()]]
    );
    assert_eq!(pulses, 0);
}

#[test]
fn a_sink_on_the_defaults_keeps_no_stamp() {
    let mut recorder = RebuildRecorder::default();
    let sink: &mut dyn SearchSink = &mut recorder;
    assert!(!sink.keeps_stamp());
    sink.stamp(4).unwrap();
    sink.stamp_content_revision(5).unwrap();
    assert_eq!(sink.stamped().unwrap(), None);
    assert_eq!(sink.stamped_content_revision().unwrap(), None);
}
