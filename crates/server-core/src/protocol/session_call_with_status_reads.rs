use super::{SessionCall, StatusReads};

impl<'a> SessionCall<'a> {
    pub fn with_status_reads(self, reads: &'a StatusReads) -> SessionCall<'a> {
        SessionCall { status_reads: Some(reads), ..self }
    }
}
