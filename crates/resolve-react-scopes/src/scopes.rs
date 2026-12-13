//! `Scopes`: the scopes one loader evaluation makes (4fdda779 frameworks/react.ts:1530-1531, `LoaderScope`).

use std::collections::HashMap;

use crate::loaded::Loaded;

/// The scopes one evaluation makes, each the names a loader binds to what they hold (`None` for a value it does not
/// read). The fork's object values hold their scope by reference, so a binding made after an object literal is read
/// is still seen through it; an arena keeps that without reference cycles.
#[derive(Default)]
pub struct Scopes(pub(super) Vec<HashMap<String, Option<Loaded>>>);
