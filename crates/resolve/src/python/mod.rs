//! Python-specific resolution: class members, `self`/`cls` member function references, pytest fixtures, a file read
//! at module scope (module globals and the modules it imports from outside the project), the driver's built-in filter
//! for dotted calls, and the type an attribute of a class holds for a call through it (`self.h.execute()`). How the
//! code around a dotted reference binds its receiver is `resolve_base::python::receiver_binding`.

pub(crate) mod attr_call;
pub(crate) mod builtins;
pub(crate) mod class_members;
pub(crate) mod fixtures;
pub(crate) mod module_scope;
pub(crate) mod path_loads;
mod match_python_member_function_ref;
pub(crate) use match_python_member_function_ref::match_python_member_function_ref;
#[cfg(test)]
mod match_python_member_function_ref_tests;
