use super::{LayerHeld, LayerReach, SynthesisGraph};
use ::resolve_base::context::ResolutionContext;

pub(crate) type ReachFn = fn(&dyn SynthesisGraph, &dyn ResolutionContext, &LayerHeld) -> LayerReach;
