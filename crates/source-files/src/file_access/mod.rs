mod canonical_path;
mod disk_file_source;
mod entry_kind_of;
mod followed_kind;
mod path_exists;
mod walked_is_dir;
pub(crate) use canonical_path::canonical_path;
pub use disk_file_source::DiskFileSource;
pub(crate) use entry_kind_of::entry_kind_of;
pub(crate) use followed_kind::followed_kind;
pub(crate) use path_exists::path_exists;
pub(crate) use walked_is_dir::walked_is_dir;
#[cfg(test)]
mod canonical_path_tests;
#[cfg(test)]
mod disk_file_source_tests;
#[cfg(test)]
mod entry_kind_of_tests;
#[cfg(test)]
mod followed_kind_tests;
#[cfg(all(test, unix))]
mod make_fifo;
#[cfg(all(test, unix))]
pub(crate) use make_fifo::make_fifo;
#[cfg(test)]
mod path_exists_tests;
#[cfg(test)]
mod walked_is_dir_tests;
