use super::status_facts::StatusFacts;
use super::status_part::StatusPart;
use ::server_core::projects::StatusLineageRead;
use std::sync::mpsc::Receiver;

impl StatusFacts {
    pub(super) fn partial(
        call: &::server_core::protocol::CliCommandCall<'_>,
        lineage: Option<Receiver<StatusLineageRead>>,
        not_read_in_time: Vec<StatusPart>,
    ) -> Self {
        let mut facts = Self {
            project_path: call.index_root.clone(),
            index_path: ::store::location::index_dir_in(&call.index_root, call.request.folder.as_deref()),
            not_read_in_time,
            ..Default::default()
        };
        facts.collect_lineage(&call.deadline, lineage, &call.not_read_in_time);
        facts
    }
}
