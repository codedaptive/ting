use super::Engine;
use crate::builder::ProjectBuilder;
use std::sync::Arc;

impl Engine {
    pub fn with_builder(self, builder: Arc<dyn ProjectBuilder>) -> Engine {
        Engine {
            builder: Some(builder),
            ..self
        }
    }
}
