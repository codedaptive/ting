use super::{IndexReaderOpener, OpenProjects};

impl OpenProjects {
    pub fn with_index_reader(self, opener: IndexReaderOpener) -> OpenProjects {
        OpenProjects {
            index_reader: Some(opener),
            ..self
        }
    }
}
