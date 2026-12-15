//! Start the builder process on the first request that needs it.

mod builder_on_demand;
mod builder_on_demand_new;
mod builder_on_demand_project_builder;
mod builder_slot;
pub use builder_on_demand::BuilderOnDemand;
