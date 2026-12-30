mod pipe_name;

pub use ccsrv_ipc::{local_endpoint, LocalListener, LocalStream};
pub use pipe_name::pipe_name;

#[cfg(test)]
mod local_endpoint_tests;
#[cfg(test)]
mod pipe_name_tests;
