//! Go standard for reference resolution.

mod go_method_key;
mod go_stdlib_method_key;
mod go_stdlib_methods;
mod go_stdlib_table;
mod go_stdlib_table_io;
mod go_stdlib_table_net;
mod go_stdlib_table_other;

pub use go_method_key::go_method_key;
pub use go_stdlib_method_key::go_stdlib_method_key;
pub use go_stdlib_methods::go_stdlib_methods;
