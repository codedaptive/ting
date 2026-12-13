//! Swift labels for reference resolution.

mod call_site_text;
mod paren_list_after;
mod retarget_swift_overload;
mod swift_argument_labels;
mod swift_call_fits_labels;
mod swift_labels_fit;

pub use call_site_text::call_site_text;
pub use retarget_swift_overload::retarget_swift_overload;
pub use swift_call_fits_labels::swift_call_fits_labels;
mod language;
pub use language::SwiftResolver;
mod is_swift_std_name_kept;
