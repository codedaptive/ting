//! Framework api for reference resolution.

mod framework_extraction_result;
mod framework_resolver;
mod framework_result;
mod is_name_pick_eligible;
mod pick_by_name_and_kind;

pub use framework_extraction_result::FrameworkExtractionResult;
pub use framework_resolver::FrameworkResolver;
pub use framework_result::framework_result;
pub use is_name_pick_eligible::is_name_pick_eligible;
pub use pick_by_name_and_kind::pick_by_name_and_kind;
