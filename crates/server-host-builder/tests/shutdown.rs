use server_host_builder::BuilderOnDemand;
use std::path::Path;

#[test]
fn stopped() {
    let builder = BuilderOnDemand::new(Path::new("/nonexistent/ccting"), Path::new("/state"));
    server_builder_api::contracts::project_builder(&builder);
}
