//! Name memo for reference resolution.

mod exact_name_memo;
mod exact_name_memo_clear;
mod exact_name_memo_file;
mod exact_name_memo_package_objects;
mod file_text;
mod kotlin_file_scope;
mod python_memo;
mod python_memo_clear;

pub use python_memo::PythonMemo;
pub use exact_name_memo::ExactNameMemo;
pub use file_text::FileText;
pub use kotlin_file_scope::{KotlinFileScope, kotlin_file_scope};
mod has_no_receiver_on_line;
pub use has_no_receiver_on_line::has_no_receiver_on_line;
mod ref_line;
pub use ref_line::ref_line;
mod is_receiver_less_call;
pub use is_receiver_less_call::is_receiver_less_call;
