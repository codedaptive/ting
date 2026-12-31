use super::status_facts::StatusFacts;
use super::status_lineage_of;
use ::tool_status::handlers::status::lineage_section;
use std::io::{self, Write};

impl StatusFacts {
    pub(super) fn write_lineage(&self, out: &mut dyn Write) -> io::Result<()> {
        if let Some(read) = &self.lineage {
            let section = lineage_section(&status_lineage_of(read));
            if !section.is_empty() {
                writeln!(out, "{section}")?;
            }
        }
        Ok(())
    }
}
