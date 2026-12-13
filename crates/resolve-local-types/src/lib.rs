//! Local types for reference resolution.

mod infer_go_local_receiver;
mod infer_local_receiver_evidence;
mod infer_local_receiver_reading;
mod infer_local_receiver_type;
mod js_written_receiver_type;

pub use infer_go_local_receiver::infer_go_local_receiver;
pub use infer_local_receiver_evidence::infer_local_receiver_evidence;
pub use infer_local_receiver_type::infer_local_receiver_type;
pub use js_written_receiver_type::js_written_receiver_type;
