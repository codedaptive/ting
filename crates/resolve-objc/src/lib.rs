//! Objc for reference resolution.

mod is_c_source_file;
mod is_objc_file_local_elsewhere;
mod is_objc_self_send_target;
mod objc_call_shape;
mod objc_receiver_reaches;
mod objc_shape;
mod objc_site;
mod objc_site_admits;
mod objc_site_read;

pub use is_c_source_file::is_c_source_file;
pub use is_objc_file_local_elsewhere::is_objc_file_local_elsewhere;
pub use objc_call_shape::objc_call_shape;
pub use objc_receiver_reaches::objc_receiver_reaches;
pub use objc_shape::ObjcShape;
pub use objc_site::ObjcSite;
