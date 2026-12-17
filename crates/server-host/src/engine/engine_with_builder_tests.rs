// codechi:test rit
use super::Engine;
use crate::builder::test_builder::RecordingBuilder;
use crate::builder::ProjectBuilder;
use ::server_core::projects::open_fake_project;
use ::server_core::projects::OpenProjects;
use ::server_core::protocol::ToolRegistry;
use std::path::Path;
use std::sync::Arc;

#[test]
fn an_engine_has_no_builder_until_it_is_given_one() {
    let engine = Engine::new(
        ToolRegistry::new(),
        OpenProjects::new(open_fake_project(), None),
    );
    assert!(engine.builder.is_none());
    let recording = Arc::new(RecordingBuilder::default());
    let engine = engine.with_builder(recording.clone());
    engine
        .builder
        .as_ref()
        .unwrap()
        .ensure(Path::new("/r"), Path::new("/r"));
    assert_eq!(recording.asked(), ["ensure /r /r"]);
    let _: &Arc<dyn ProjectBuilder> = engine.builder.as_ref().unwrap();
}
