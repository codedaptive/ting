use super::status_facts::StatusFacts;
use super::status_part::StatusPart;
use ::server_core::deadline::Deadline;
use ::server_core::projects::StatusLineageRead;
use std::sync::mpsc::Receiver;

impl StatusFacts {
    pub(super) fn collect_lineage(
        &mut self,
        deadline: &Deadline,
        lineage: Option<Receiver<StatusLineageRead>>,
        builder_late: &[&str],
    ) {
        self.lineage = match lineage {
            Some(rx) => deadline.wait_for(&rx),
            None => Some(StatusLineageRead::NotRead),
        };
        if self.lineage.is_none() {
            self.not_read_in_time.push(StatusPart::Lineage);
        }
        self.not_read_in_time.extend(StatusPart::late_builder(builder_late));
    }
}
