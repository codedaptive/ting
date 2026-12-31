use std::path::Path;

use ::search::search::SearchSink;
use super::SinkCall;
use ::shared::Node;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RecordingSearchSink {
    pub calls: Vec<SinkCall>,
    pub failing: bool,
    pub stamp: Option<u64>,
    pub content_stamp: bool,
}

fn take(sink: &mut RecordingSearchSink, call: SinkCall) -> Result<(), String> {
    sink.calls.push(call);
    if sink.failing {
        Err("the recording sink was set to fail".to_string())
    } else {
        Ok(())
    }
}

fn ids(nodes: &[Node]) -> Vec<String> {
    nodes.iter().map(|n| n.id.clone()).collect()
}

impl SearchSink for RecordingSearchSink {
    fn rebuild(&mut self, nodes: &[Node]) -> Result<(), String> {
        take(self, SinkCall::Rebuild { node_ids: ids(nodes) })
    }

    fn begin(&mut self) -> Result<(), String> {
        take(self, SinkCall::Begin)
    }

    fn replace_file(&mut self, path: &str, nodes: &[Node]) -> Result<(), String> {
        let path = path.to_string();
        take(self, SinkCall::ReplaceFile { path, node_ids: ids(nodes) })
    }

    fn remove_file(&mut self, path: &str) -> Result<(), String> {
        take(self, SinkCall::RemoveFile { path: path.to_string() })
    }

    fn commit(&mut self) -> Result<(), String> {
        take(self, SinkCall::Commit)
    }

    fn discard(&mut self, db_path: &Path) -> Result<(), String> {
        take(self, SinkCall::Discard { db_path: db_path.to_path_buf() })
    }

    fn stamp_content_revision(&mut self, revision: u64) -> Result<(), String> {
        take(self, SinkCall::Stamp { revision })?;
        self.stamp = Some(revision);
        self.content_stamp = true;
        Ok(())
    }

    fn stamped(&mut self) -> Result<Option<u64>, String> {
        if self.failing {
            Err("the recording sink was set to fail".to_string())
        } else {
            Ok(self.stamp)
        }
    }

    fn stamped_content_revision(&mut self) -> Result<Option<u64>, String> {
        Ok(self.stamped()?.filter(|_| self.content_stamp))
    }

    fn keeps_stamp(&self) -> bool {
        true
    }
}
