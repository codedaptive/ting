//! cfquery extraction holds no per-file state and no hooks: the default walker reads the calls.

#[derive(Default)]
pub struct CfqueryExtractor;
