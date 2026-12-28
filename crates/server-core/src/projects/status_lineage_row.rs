use ::store::registry::{LineageNewest, LineageStep};

#[derive(Debug, Clone, PartialEq)]
pub struct StatusLineageRow {
    pub step: LineageStep,
    pub graphs: LineageNewest,
}
