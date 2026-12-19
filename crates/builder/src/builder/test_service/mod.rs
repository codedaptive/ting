//! Event-driven unit-test service teardown before repository guards drop.

mod await_condition;
mod test_service;
mod test_service_deref;
mod test_service_deref_mut;
mod test_service_drop;
mod wait_guard;
pub(super) use test_service::TestService;
#[cfg(test)]
mod await_condition_tests;
#[cfg(test)]
mod test_service_tests;
#[cfg(test)]
mod test_service_deref_tests;
#[cfg(test)]
mod test_service_deref_mut_tests;
#[cfg(test)]
mod test_service_drop_tests;
