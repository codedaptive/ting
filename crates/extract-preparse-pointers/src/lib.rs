//! The C function-pointer extraction sweep (upstream's `cfnptr_scan_files`, which its Node layer exposes) in Rust
//! form: raw C text and struct extents in, the per-file facts resolve's fn-pointer synthesizer links out. The scan
//! itself is the kernel's `crate::cfnptr::scan_file`; these types carry its input and output across the crate's
//! public surface.

mod cfnptr_facts;
mod cfnptr_field;
mod cfnptr_file_in;
mod cfnptr_scan_files;
mod cfnptr_struct_in;
mod cfnptr_struct_out;
pub use cfnptr_facts::CfnptrFacts;
pub use cfnptr_field::CfnptrField;
pub use cfnptr_file_in::CfnptrFileIn;
pub use cfnptr_scan_files::cfnptr_scan_files;
pub use cfnptr_struct_in::CfnptrStructIn;
pub use cfnptr_struct_out::CfnptrStructOut;
