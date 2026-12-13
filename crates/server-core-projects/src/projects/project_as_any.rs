//! A project handle as `Any`, so a caller can reach the concrete handle behind the trait object.

use tool_protocol::ProjectHandle;
use std::any::Any;

/// The handle upcast to `&dyn Any` (`Any` is a supertrait of `ProjectHandle`). The caller downcasts it to the
/// type it opened, e.g. `project_as_any(&*handle).downcast_ref::<FakeProject>()`; another type gives `None`.
pub fn project_as_any(handle: &dyn ProjectHandle) -> &dyn Any {
    handle
}
