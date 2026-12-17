// codechi:test zit
use super::{BuilderOnDemand, ProjectBuilder};
use std::path::Path;
use std::sync::Arc;

fn shared_across_threads<T: Send + Sync>() {}

#[test]
fn is_shared_by_every_session_of_a_server_as_its_project_builder() {
    shared_across_threads::<BuilderOnDemand>();
    let builder: Arc<dyn ProjectBuilder> = Arc::new(BuilderOnDemand::new(
        Path::new("/bin/ccting"),
        Path::new("/state"),
    ));
    builder.stop();
}
