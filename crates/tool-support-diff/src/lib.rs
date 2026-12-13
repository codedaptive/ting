//! Read changed files and apply patch hunks in post-image coordinates.

mod apply_hunks;
mod change_status;
mod change_status_as_str;
mod changed_file;
mod changed_files;
mod changed_set;
mod hunk;
mod hunk_cursor;
mod hunk_line;
mod hunk_shape;
mod line_range;
mod read_hunk_line;
mod ref_exists;
mod strip_prefix;
mod unquote_c;

pub use apply_hunks::apply_hunks;
pub use change_status::ChangeStatus;
pub use changed_file::ChangedFile;
pub use changed_files::changed_files;
pub use changed_set::ChangedSet;
pub use hunk::Hunk;
pub use hunk_line::HunkLine;
pub use hunk_shape::HunkShape;
pub use line_range::LineRange;
pub use ref_exists::ref_exists;
