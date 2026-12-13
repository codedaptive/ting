//! Choose the indexed workspace for a prompt.

mod frontload_plan;
mod frontload_probes;
mod plan_frontload;
mod store_probes;

pub use frontload_plan::FrontloadPlan;
pub use frontload_probes::FrontloadProbes;
pub use plan_frontload::plan_frontload;
pub use store_probes::StoreProbes;
